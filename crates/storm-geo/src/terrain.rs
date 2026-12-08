//! Engine elevation grids (lot P2.3): land + sea heights read on demand from cell files.
//!
//! # Layout on disk
//! `<root>/L<level>/N<lat>_E<lon>.ster`, one file per 1 x 1 degree cell, named after its
//! south-west corner. Levels: 0 = 1 arc-second (about 30 m), 1 = 3 arc-seconds (about 90 m),
//! 2 = 15 arc-seconds (about 450 m). Level 0 only covers the combat zone.
//!
//! # Cell file (format 1, little-endian)
//! ```text
//! magic "STORMTER" | format u32 | level u32 | lat i32 | lon i32 | per_degree u32 | tile u32 | tiles u32
//! index: tiles x { offset u64 | len u32 | constant i16 | reserved u16 }   (len 0 = constant tile)
//! payloads: zlib( TILE x TILE int16, row by row, each row delta-encoded with wrapping arithmetic )
//! ```
//! Tiles are 240 x 240 cells, so that a degree holds a whole number of them at every level
//! (15 x 15, 5 x 5 and 1 x 1).
//!
//! # Sampling
//! Value (row r, column c) of a cell is the height at the centre of its pixel:
//! latitude `lat + 1 - (r + 0.5) / per_degree`, longitude `lon + (c + 0.5) / per_degree`
//! (GDAL "pixel is area" convention of the preparation chain). Heights are integer metres;
//! [`Terrain::height`] interpolates bilinearly between the four surrounding centres, across
//! tile and cell boundaries. The result is a pure function of the files: the tile cache only
//! changes speed, never values.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, RwLock};

pub const MAGIC: &[u8; 8] = b"STORMTER";
pub const FORMAT: u32 = 1;
pub const TILE: usize = 240;
/// Cells per degree for levels 0, 1 and 2.
pub const PER_DEGREE: [u32; 3] = [3600, 1200, 240];
const HEADER: usize = 8 + 4 * 7;
const ENTRY: usize = 16;
const ROW_BYTES: usize = TILE * 2;

#[derive(Debug)]
pub enum TerrainError {
    Io(io::Error),
    Format(String),
}

impl std::fmt::Display for TerrainError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TerrainError::Io(e) => write!(f, "terrain: {e}"),
            TerrainError::Format(m) => write!(f, "terrain: {m}"),
        }
    }
}

impl std::error::Error for TerrainError {}

impl From<io::Error> for TerrainError {
    fn from(e: io::Error) -> Self {
        TerrainError::Io(e)
    }
}

fn bad(m: String) -> TerrainError {
    TerrainError::Format(m)
}

/// Faults met while reading cells (corrupt file or tile), not yet taken by the application.
static FAULTS: Mutex<Vec<String>> = Mutex::new(Vec::new());
const FAULTS_MAX: usize = 64;

/// Records a read fault: printed on the error output and kept for [`take_faults`]. A corrupt cell
/// or tile is then treated as absent (the next coarser level answers, else sea level): the
/// simulation goes on, and the same files always give the same heights.
fn fault(e: &TerrainError) {
    eprintln!("{e} (ignored: the next coarser level is used)");
    let mut f = FAULTS.lock().unwrap_or_else(|p| p.into_inner());
    if f.len() < FAULTS_MAX { f.push(e.to_string()); }
}

/// Terrain read faults since the last call (corrupt cells or tiles, each now ignored), so that
/// the application can tell the player.
pub fn take_faults() -> Vec<String> {
    std::mem::take(&mut *FAULTS.lock().unwrap_or_else(|p| p.into_inner()))
}

/// File name of a cell, from its south-west corner (whole degrees).
pub fn cell_name(lat: i32, lon: i32) -> String {
    let ns = if lat >= 0 { format!("N{lat:02}") } else { format!("S{:02}", -lat) };
    let ew = if lon >= 0 { format!("E{lon:03}") } else { format!("W{:03}", -lon) };
    format!("{ns}_{ew}.ster")
}

#[derive(Clone, Copy)]
struct Entry {
    offset: u64,
    len: u32,
    constant: i16,
}

struct Cell {
    path: PathBuf,
    entries: Vec<Entry>,
}

type CellKey = (u8, i32, i32);
type TileKey = (u8, i32, i32, u32);

/// Bounded tile cache, least recently used out. Ordered maps only (engine rule, ADR-04).
/// Hits take a shared read lock and stamp the tile atomically, so threads reading the same
/// region do not queue; only misses take the write lock. The cache never changes a value.
struct Cache {
    cells: BTreeMap<CellKey, Option<Arc<Cell>>>,
    tiles: BTreeMap<TileKey, (Arc<AtomicU64>, Arc<[i16]>)>,
    /// Tiles that could not be decoded (corrupt payload): absent from then on.
    bad: BTreeSet<TileKey>,
    capacity: usize,
}

/// Elevation of a theatre, read on demand from its cell files.
pub struct Terrain {
    root: PathBuf,
    levels: Vec<u8>,
    cache: RwLock<Cache>,
    clock: AtomicU64,
    /// Unique identity of this instance, for the thread-local memo.
    id: u64,
}

static NEXT_TERRAIN: AtomicU64 = AtomicU64::new(1);

thread_local! {
    /// Last tiles read by this thread: (terrain identity, key, data), most recent first. Spares
    /// the shared cache's lock and counters on runs of samples in the same tiles.
    static LAST_TILES: std::cell::RefCell<Vec<LastTile>> = const { std::cell::RefCell::new(Vec::new()) };
}
const LAST_TILES_MAX: usize = 6;
type LastTile = (u64, TileKey, Arc<[i16]>);

impl Terrain {
    /// Opens a terrain folder. `capacity` = number of decoded tiles kept in memory
    /// (one tile = 112.5 KiB; 1 000 tiles ≈ 110 MiB).
    pub fn open(root: impl AsRef<Path>, capacity: usize) -> Result<Terrain, TerrainError> {
        let root = root.as_ref().to_path_buf();
        let levels: Vec<u8> = (0..PER_DEGREE.len() as u8).filter(|l| root.join(format!("L{l}")).is_dir()).collect();
        if levels.is_empty() {
            return Err(bad(format!("no level folder (L0, L1, L2) in {}", root.display())));
        }
        Ok(Terrain {
            root,
            levels,
            cache: RwLock::new(Cache { cells: BTreeMap::new(), tiles: BTreeMap::new(), bad: BTreeSet::new(), capacity: capacity.max(4) }),
            clock: AtomicU64::new(0),
            id: NEXT_TERRAIN.fetch_add(1, Ordering::Relaxed),
        })
    }

    /// Levels present on disk, finest first.
    pub fn levels(&self) -> &[u8] {
        &self.levels
    }

    /// Height (m) at a point, from the finest level that covers it; 0 (sea level) outside the theatre.
    pub fn height(&self, lat_deg: f64, lon_deg: f64) -> f64 {
        for &l in &self.levels {
            if let Some(h) = self.height_at(l, lat_deg, lon_deg) {
                return h;
            }
        }
        0.0
    }

    /// Bilinear height (m) on one level, or `None` if one of the four samples is not covered.
    pub fn height_at(&self, level: u8, lat_deg: f64, lon_deg: f64) -> Option<f64> {
        let per = f64::from(PER_DEGREE[level as usize]);
        let y = lat_deg * per - 0.5;
        let x = lon_deg * per - 0.5;
        let (j0, i0) = (y.floor(), x.floor());
        let (fy, fx) = (y - j0, x - i0);
        let (j0, i0) = (j0 as i64, i0 as i64);
        // Fast path: the four samples lie in one tile (all but one row and column of each tile).
        let per_i = i64::from(PER_DEGREE[level as usize]);
        let (row, col) = (per_i - 1 - j0.rem_euclid(per_i), i0.rem_euclid(per_i));
        if row >= 1 && !(row as usize).is_multiple_of(TILE) && (col as usize) % TILE != TILE - 1 {
            let (lat, lon) = (j0.div_euclid(per_i) as i32, i0.div_euclid(per_i) as i32);
            let (row, col) = (row as usize, col as usize);
            let t = (row / TILE) * (per_i as usize / TILE) + col / TILE;
            let tile = self.tile(level, lat, lon, t as u32)?;
            let (r, c) = (row % TILE, col % TILE);
            let at = |r: usize, c: usize| f64::from(tile[r * TILE + c]);
            // Row r is the southern sample (j0), row r − 1 the northern one (j0 + 1).
            let (s00, s01, s10, s11) = (at(r, c), at(r, c + 1), at(r - 1, c), at(r - 1, c + 1));
            let south = s00 + (s01 - s00) * fx;
            let north = s10 + (s11 - s10) * fx;
            return Some(south + (north - south) * fy);
        }
        let s00 = f64::from(self.sample(level, j0, i0)?);
        let s01 = f64::from(self.sample(level, j0, i0 + 1)?);
        let s10 = f64::from(self.sample(level, j0 + 1, i0)?);
        let s11 = f64::from(self.sample(level, j0 + 1, i0 + 1)?);
        let south = s00 + (s01 - s00) * fx;
        let north = s10 + (s11 - s10) * fx;
        Some(south + (north - south) * fy)
    }

    /// Raw sample by global indices: `j` counts pixel rows northwards from the equator,
    /// `i` pixel columns eastwards from the Greenwich meridian, at this level's resolution.
    pub fn sample(&self, level: u8, j: i64, i: i64) -> Option<i16> {
        let per = i64::from(PER_DEGREE[level as usize]);
        let (lat, lon) = (j.div_euclid(per) as i32, i.div_euclid(per) as i32);
        let row = (per - 1 - j.rem_euclid(per)) as usize;
        let col = i.rem_euclid(per) as usize;
        let tiles_per_side = per as usize / TILE;
        let t = (row / TILE) * tiles_per_side + col / TILE;
        let tile = self.tile(level, lat, lon, t as u32)?;
        Some(tile[(row % TILE) * TILE + col % TILE])
    }

    fn tile(&self, level: u8, lat: i32, lon: i32, t: u32) -> Option<Arc<[i16]>> {
        let key = (level, lat, lon, t);
        let hit = LAST_TILES.with(|l| {
            let mut l = l.borrow_mut();
            let k = l.iter().position(|(id, k, _)| *id == self.id && *k == key)?;
            let e = l.remove(k);
            let d = e.2.clone();
            l.insert(0, e);
            Some(d)
        });
        if hit.is_some() { return hit; }
        let d = self.tile_shared(key)?;
        LAST_TILES.with(|l| {
            let mut l = l.borrow_mut();
            l.insert(0, (self.id, key, d.clone()));
            l.truncate(LAST_TILES_MAX);
        });
        Some(d)
    }

    fn tile_shared(&self, key: TileKey) -> Option<Arc<[i16]>> {
        let (level, lat, lon, t) = key;
        let now = self.clock.fetch_add(1, Ordering::Relaxed);
        {
            let c = self.cache.read().unwrap_or_else(|p| p.into_inner());
            if let Some((stamp, data)) = c.tiles.get(&key) {
                stamp.store(now, Ordering::Relaxed);
                return Some(data.clone());
            }
            // A known missing cell: no tile, no write lock.
            if let Some(None) = c.cells.get(&(level, lat, lon)) { return None; }
            if c.bad.contains(&key) { return None; }
        }
        let mut c = self.cache.write().unwrap_or_else(|p| p.into_inner());
        if let Some((stamp, data)) = c.tiles.get(&key) {
            stamp.store(now, Ordering::Relaxed);
            return Some(data.clone());
        }
        if c.bad.contains(&key) { return None; }
        let cell = match c.cells.get(&(level, lat, lon)) {
            Some(cell) => cell.clone()?,
            None => {
                let path = self.root.join(format!("L{level}")).join(cell_name(lat, lon));
                let cell = if path.exists() {
                    // A corrupt file is a preparation error: reported, then treated as absent
                    // (registry V0b: no panic in the engine thread).
                    match read_index(&path, level, lat, lon) {
                        Ok(cell) => Some(Arc::new(cell)),
                        Err(e) => { fault(&e); None }
                    }
                } else {
                    None
                };
                c.cells.insert((level, lat, lon), cell.clone());
                cell?
            }
        };
        // Decompressed outside the lock, so that other threads keep reading meanwhile; two
        // threads may decode the same tile, the second insert keeps the first.
        drop(c);
        let read = read_tile(&cell, t as usize);
        let mut c = self.cache.write().unwrap_or_else(|p| p.into_inner());
        let data: Arc<[i16]> = match read {
            Ok(v) => v.into(),
            Err(e) => {
                if c.bad.insert(key) { fault(&e); }
                return None;
            }
        };
        if let Some((stamp, data)) = c.tiles.get(&key) {
            stamp.store(now, Ordering::Relaxed);
            return Some(data.clone());
        }
        if c.tiles.len() >= c.capacity {
            // Evict the least recently stamped eighth in one pass (a scan only happens on a miss).
            let mut by_age: Vec<(u64, TileKey)> = c.tiles.iter().map(|(k, (s, _))| (s.load(Ordering::Relaxed), *k)).collect();
            by_age.sort_unstable();
            for (_, k) in by_age.iter().take((c.capacity / 8).max(1)) { c.tiles.remove(k); }
        }
        c.tiles.insert(key, (Arc::new(AtomicU64::new(now)), data.clone()));
        Some(data)
    }
}

fn u32_at(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes(b[o..o + 4].try_into().unwrap())
}

fn read_index(path: &Path, level: u8, lat: i32, lon: i32) -> Result<Cell, TerrainError> {
    read_index_raw(path, level, lat, lon).map_err(|e| match e {
        TerrainError::Io(e) => bad(format!("{}: {e}", path.display())),
        e => e,
    })
}

fn read_index_raw(path: &Path, level: u8, lat: i32, lon: i32) -> Result<Cell, TerrainError> {
    let mut f = File::open(path)?;
    let mut h = [0u8; HEADER];
    f.read_exact(&mut h)?;
    let name = path.display();
    if &h[..8] != MAGIC {
        return Err(bad(format!("{name}: not a STORM terrain cell")));
    }
    let fields = [u32_at(&h, 8), u32_at(&h, 12), u32_at(&h, 16), u32_at(&h, 20), u32_at(&h, 24), u32_at(&h, 28)];
    let per = PER_DEGREE[level as usize];
    let expect = [FORMAT, u32::from(level), lat as u32, lon as u32, per, TILE as u32];
    if fields != expect {
        return Err(bad(format!("{name}: header {fields:?}, expected {expect:?}")));
    }
    let tiles = u32_at(&h, 32) as usize;
    let side = per as usize / TILE;
    if tiles != side * side {
        return Err(bad(format!("{name}: {tiles} tiles, expected {}", side * side)));
    }
    let mut idx = vec![0u8; tiles * ENTRY];
    f.read_exact(&mut idx)?;
    let entries = idx
        .as_chunks::<ENTRY>()
        .0
        .iter()
        .map(|e| Entry {
            offset: u64::from_le_bytes(e[0..8].try_into().unwrap()),
            len: u32_at(e, 8),
            constant: i16::from_le_bytes([e[12], e[13]]),
        })
        .collect();
    Ok(Cell { path: path.to_path_buf(), entries })
}

fn read_tile(cell: &Cell, t: usize) -> Result<Vec<i16>, TerrainError> {
    read_tile_raw(cell, t).map_err(|e| match e {
        TerrainError::Io(e) => bad(format!("{}: tile {t}: {e}", cell.path.display())),
        e => e,
    })
}

fn read_tile_raw(cell: &Cell, t: usize) -> Result<Vec<i16>, TerrainError> {
    let e = cell.entries[t];
    if e.len == 0 {
        return Ok(vec![e.constant; TILE * TILE]);
    }
    let mut f = File::open(&cell.path)?;
    // A damaged index entry must not ask for more bytes than the file holds.
    let size = f.metadata()?.len();
    if e.offset.checked_add(u64::from(e.len)).is_none_or(|end| end > size) {
        return Err(bad(format!("{}: tile {t}: {} bytes at {} beyond the end of the file ({size} bytes)", cell.path.display(), e.len, e.offset)));
    }
    f.seek(SeekFrom::Start(e.offset))?;
    let mut z = vec![0u8; e.len as usize];
    f.read_exact(&mut z)?;
    let raw = miniz_oxide::inflate::decompress_to_vec_zlib(&z)
        .map_err(|err| bad(format!("{}: tile {t}: zlib {:?}", cell.path.display(), err.status)))?;
    if raw.len() != TILE * TILE * 2 {
        return Err(bad(format!("{}: tile {t}: {} bytes", cell.path.display(), raw.len())));
    }
    let mut out = Vec::with_capacity(TILE * TILE);
    for row in raw.as_chunks::<ROW_BYTES>().0 {
        let mut acc = 0i16;
        for v in row.as_chunks::<2>().0 {
            acc = acc.wrapping_add(i16::from_le_bytes(*v));
            out.push(acc);
        }
    }
    Ok(out)
}

/// Writes one cell file (used by tests and tools; the production files come from
/// `tools/geo/build_engine_grids.py`: same layout and values; zlib streams may differ byte-wise).
/// `values` holds per_degree x per_degree heights, row 0 = northernmost.
pub fn write_cell(path: &Path, level: u8, lat: i32, lon: i32, values: &[i16]) -> io::Result<()> {
    let per = PER_DEGREE[level as usize] as usize;
    assert_eq!(values.len(), per * per);
    let side = per / TILE;
    let mut index = Vec::with_capacity(side * side * ENTRY);
    let mut payload = Vec::new();
    let base = (HEADER + side * side * ENTRY) as u64;
    for tr in 0..side {
        for tc in 0..side {
            let mut raw = Vec::with_capacity(TILE * TILE * 2);
            let first = values[tr * TILE * per + tc * TILE];
            let mut constant = true;
            for r in 0..TILE {
                let row = &values[(tr * TILE + r) * per + tc * TILE..][..TILE];
                let mut prev = 0i16;
                for &v in row {
                    constant &= v == first;
                    raw.extend_from_slice(&v.wrapping_sub(prev).to_le_bytes());
                    prev = v;
                }
            }
            let (offset, len) = if constant {
                (0u64, 0u32)
            } else {
                let z = miniz_oxide::deflate::compress_to_vec_zlib(&raw, 6);
                let at = base + payload.len() as u64;
                payload.extend_from_slice(&z);
                (at, z.len() as u32)
            };
            index.extend_from_slice(&offset.to_le_bytes());
            index.extend_from_slice(&len.to_le_bytes());
            index.extend_from_slice(&(if constant { first } else { 0 }).to_le_bytes());
            index.extend_from_slice(&[0, 0]);
        }
    }
    let mut out = Vec::with_capacity(base as usize + payload.len());
    out.extend_from_slice(MAGIC);
    for v in [FORMAT, u32::from(level), lat as u32, lon as u32, per as u32, TILE as u32, (side * side) as u32] {
        out.extend_from_slice(&v.to_le_bytes());
    }
    out.extend_from_slice(&index);
    out.extend_from_slice(&payload);
    std::fs::write(path, out)
}

/// The engine reads ground elevation through `storm_core::ground::Land`; the cover comes with the
/// land-cover grids (lot P3.5) and is unknown on a bare terrain.
/// Ground vehicles read the 3″ level first (about 90 m: enough for slopes over the 30 m look-ahead,
/// and 25 times fewer tiles than 1″), then 15″, then 1″.
impl storm_core::ground::Land for Terrain {
    fn elevation(&self, lat: f64, lon: f64) -> f64 {
        let d = 180.0 / storm_core::math::PI;
        for l in [1u8, 2, 0] {
            if self.levels.contains(&l) && let Some(h) = self.height_at(l, lat * d, lon * d) { return h; }
        }
        0.0
    }
    fn cover(&self, _: f64, _: f64) -> storm_core::ground::Cover { storm_core::ground::Cover::Unknown }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("storm-terrain-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    /// Synthetic cell: height = a plane in metres.
    fn plane(level: u8, lat: i32, lon: i32) -> Vec<i16> {
        let per = PER_DEGREE[level as usize] as usize;
        let mut v = vec![0i16; per * per];
        for r in 0..per {
            for c in 0..per {
                let (y, x) = ((lat as f64 + 1.0 - (r as f64 + 0.5) / per as f64), (lon as f64 + (c as f64 + 0.5) / per as f64));
                v[r * per + c] = (100.0 * (y - 54.0) + 10.0 * (x - 20.0)) as i16;
            }
        }
        v
    }

    #[test]
    fn round_trip_and_sampling() {
        let d = tmp("rt");
        std::fs::create_dir_all(d.join("L2")).unwrap();
        write_cell(&d.join("L2").join(cell_name(55, 20)), 2, 55, 20, &vec![-40i16; 240 * 240]).unwrap();
        for (lat, lon) in [(54, 20), (54, 21), (55, 21)] {
            write_cell(&d.join("L2").join(cell_name(lat, lon)), 2, lat, lon, &plane(2, lat, lon)).unwrap();
        }
        let t = Terrain::open(&d, 8).unwrap();
        assert_eq!(t.levels(), &[2]);
        // Pixel centres return the stored value exactly.
        let per = 240.0;
        let v = plane(2, 54, 21);
        let (r, c) = (100usize, 37usize);
        let (lat, lon) = (55.0 - (r as f64 + 0.5) / per, 21.0 + (c as f64 + 0.5) / per);
        assert_eq!(t.height_at(2, lat, lon), Some(f64::from(v[r * 240 + c])));
        // Constant (sea) cell.
        assert_eq!(t.height(55.5, 20.5), -40.0);
        // Bilinear across the 21°E cell boundary stays between its neighbours.
        let h = t.height(54.5, 21.0);
        let (a, b) = (t.height_at(2, 54.5, 21.0 - 0.5 / per).unwrap(), t.height_at(2, 54.5, 21.0 + 0.5 / per).unwrap());
        assert!(h >= a.min(b) && h <= a.max(b), "{a} {h} {b}");
        // Outside the cells: sea level; the cache stayed within its bound.
        assert_eq!(t.height(40.0, 20.0), 0.0);
        assert!(t.cache.read().unwrap().tiles.len() <= 8);
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn single_tile_fast_path_equals_four_samples() {
        let d = tmp("fast");
        std::fs::create_dir_all(d.join("L1")).unwrap();
        let per = 1200usize;
        let mut v = vec![0i16; per * per];
        for (k, x) in v.iter_mut().enumerate() { *x = ((k * 7919) % 613) as i16 - 100; }
        write_cell(&d.join("L1").join(cell_name(54, 20)), 1, 54, 20, &v).unwrap();
        let t = Terrain::open(&d, 64).unwrap();
        let p = 1200.0;
        for k in 0..5000 {
            let (lat, lon) = (54.0 + 1.0 / p + (k as f64 * 0.618_034) % 0.998, 20.0 + 1.0 / p + (k as f64 * 0.414_214) % 0.998);
            let (y, x) = (lat * p - 0.5, lon * p - 0.5);
            let (j0, i0) = (y.floor() as i64, x.floor() as i64);
            let (fy, fx) = (y - y.floor(), x - x.floor());
            let s = |j, i| f64::from(t.sample(1, j, i).unwrap());
            let south = s(j0, i0) + (s(j0, i0 + 1) - s(j0, i0)) * fx;
            let north = s(j0 + 1, i0) + (s(j0 + 1, i0 + 1) - s(j0 + 1, i0)) * fx;
            assert_eq!(t.height_at(1, lat, lon).unwrap(), south + (north - south) * fy, "{lat} {lon}");
        }
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn finest_level_first() {
        let d = tmp("lv");
        for l in [0u8, 2] {
            std::fs::create_dir_all(d.join(format!("L{l}"))).unwrap();
        }
        let per = 3600usize;
        write_cell(&d.join("L0").join(cell_name(54, 20)), 0, 54, 20, &vec![7i16; per * per]).unwrap();
        write_cell(&d.join("L2").join(cell_name(54, 20)), 2, 54, 20, &vec![3i16; 240 * 240]).unwrap();
        write_cell(&d.join("L2").join(cell_name(54, 21)), 2, 54, 21, &vec![3i16; 240 * 240]).unwrap();
        let t = Terrain::open(&d, 16).unwrap();
        assert_eq!(t.height(54.5, 20.5), 7.0);
        // Next to the 30 m cell's east edge, level 0 lacks a sample: level 2 answers.
        assert_eq!(t.height(54.5, 20.99999), 3.0);
        assert_eq!(t.height(54.5, 21.5), 3.0);
        // A constant 30 m cell is 225 index entries and no payload.
        let len = std::fs::metadata(d.join("L0").join(cell_name(54, 20))).unwrap().len();
        assert_eq!(len as usize, HEADER + 225 * ENTRY);
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn corrupt_cells_and_tiles_fall_back_without_panic() {
        let d = tmp("corrupt");
        for l in [1u8, 2] { std::fs::create_dir_all(d.join(format!("L{l}"))).unwrap(); }
        for lon in [20, 21] {
            write_cell(&d.join("L2").join(cell_name(54, lon)), 2, 54, lon, &vec![3i16; 240 * 240]).unwrap();
        }
        // Level 1, 54°N 20°E: a varied cell whose tile payloads are then overwritten with garbage.
        let per = 1200usize;
        let v: Vec<i16> = (0..per * per).map(|k| ((k * 7919) % 613) as i16).collect();
        let p = d.join("L1").join(cell_name(54, 20));
        write_cell(&p, 1, 54, 20, &v).unwrap();
        let mut b = std::fs::read(&p).unwrap();
        let start = HEADER + 25 * ENTRY;
        for x in &mut b[start..] { *x = 0x5a; }
        std::fs::write(&p, &b).unwrap();
        // Level 1, 54°N 21°E: not a terrain cell at all.
        std::fs::write(d.join("L1").join(cell_name(54, 21)), b"garbage").unwrap();
        let t = Terrain::open(&d, 16).unwrap();
        assert_eq!(t.height(54.5, 20.5), 3.0);
        assert_eq!(t.height(54.5, 21.5), 3.0);
        // Asked again: same answer, from the memory of the bad tile and cell.
        assert_eq!(t.height(54.5, 20.5), 3.0);
        let faults = take_faults();
        assert!(faults.iter().any(|f| f.contains("N54_E020") && f.contains("tile")), "{faults:?}");
        assert!(faults.iter().any(|f| f.contains("N54_E021")), "{faults:?}");
        // An index entry pointing past the end of the file is refused before any allocation.
        let mut b = std::fs::read(&p).unwrap();
        b[HEADER + 8..HEADER + 12].copy_from_slice(&u32::MAX.to_le_bytes());
        std::fs::write(&p, &b).unwrap();
        let cell = read_index(&p, 1, 54, 20).unwrap();
        assert!(read_tile(&cell, 0).is_err());
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn corrupt_header_is_reported() {
        let d = tmp("bad");
        std::fs::create_dir_all(d.join("L2")).unwrap();
        let p = d.join("L2").join(cell_name(54, 20));
        write_cell(&p, 2, 54, 20, &vec![1i16; 240 * 240]).unwrap();
        assert!(read_index(&p, 2, 54, 21).is_err());
        std::fs::write(&p, b"garbage").unwrap();
        assert!(read_index(&p, 2, 54, 20).is_err());
        std::fs::remove_dir_all(d).unwrap();
    }
}
