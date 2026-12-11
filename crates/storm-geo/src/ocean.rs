//! Monthly ocean climatology of a sea (lot P3.8): sound speed, temperature and salinity profiles
//! on a grid of about 5 km and 25 levels, built by `tools/geo/build_ocean_grid.py` from the
//! Copernicus Marine reanalyses (2014–2023 means): Baltic (`ocean/baltic-sound.stoc`) and, since
//! lot P10.99, Black Sea (`ocean/black-sea-sound.stoc`). File layout: see that script.
//! Months decode on first use and stay in memory (about 5 MB per field and month).
//! [`Oceans`] gathers the seas of a data folder: a point is answered by the sea that covers it.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::{Arc, RwLock};

const MAGIC: &[u8; 8] = b"STORMOCN";
const NODATA: i16 = i16::MIN;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Field { SoundSpeed, Temperature, Salinity }

impl Field {
    fn index(self) -> usize { match self { Field::SoundSpeed => 0, Field::Temperature => 1, Field::Salinity => 2 } }
    fn decode(self, v: i16) -> f64 {
        match self { Field::SoundSpeed => 1400.0 + f64::from(v) / 20.0, _ => f64::from(v) / 100.0 }
    }
}

/// Decoded (field, month) blocks.
type Blocks = BTreeMap<(Field, usize), Arc<Vec<i16>>>;

pub struct Ocean {
    bytes: Vec<u8>,
    months: usize,
    nlat: usize,
    nlon: usize,
    nlev: usize,
    lat0: f64,
    dlat: f64,
    lon0: f64,
    dlon: f64,
    depths: Vec<f64>,
    pub years: u32,
    pub first_year: u32,
    index: Vec<(u64, u32)>,
    cache: RwLock<Blocks>,
    /// FNV-1a hash of the file, computed once at opening: `identity` is called for every ship at
    /// every step (sea-floor limit), and hashing the whole file each time cost a factor of 30.
    id: u64,
}

fn rd<const N: usize>(b: &[u8], o: &mut usize) -> Result<[u8; N], String> {
    let v = b.get(*o..*o + N).ok_or("truncated ocean file")?.try_into().map_err(|_| "truncated ocean file")?;
    *o += N;
    Ok(v)
}

impl Ocean {
    pub fn open(path: impl AsRef<Path>) -> Result<Ocean, String> {
        let p = path.as_ref();
        let bytes = std::fs::read(p).map_err(|e| format!("{}: {e}", p.display()))?;
        if bytes.len() < 8 || &bytes[..8] != MAGIC { return Err(format!("{}: not a STORM ocean file", p.display())); }
        let mut o = 8;
        let u = |o: &mut usize| rd::<4>(&bytes, o).map(u32::from_le_bytes);
        let d = |o: &mut usize| rd::<8>(&bytes, o).map(f64::from_le_bytes);
        let version = u(&mut o)?;
        if version != 1 { return Err(format!("{}: ocean format {version} not supported", p.display())); }
        let (months, nlat, nlon, nlev) = (u(&mut o)? as usize, u(&mut o)? as usize, u(&mut o)? as usize, u(&mut o)? as usize);
        let (lat0, dlat, lon0, dlon) = (d(&mut o)?, d(&mut o)?, d(&mut o)?, d(&mut o)?);
        let mut depths = Vec::with_capacity(nlev);
        for _ in 0..nlev { depths.push(f64::from(f32::from_le_bytes(rd::<4>(&bytes, &mut o)?))); }
        let (years, first_year) = (u(&mut o)?, u(&mut o)?);
        let mut index = Vec::with_capacity(3 * months);
        for _ in 0..3 * months {
            let off = u64::from_le_bytes(rd::<8>(&bytes, &mut o)?);
            index.push((off, u(&mut o)?));
        }
        let id = storm_core::acoustic::fnv1a(&bytes);
        Ok(Ocean { id, bytes, months, nlat, nlon, nlev, lat0, dlat, lon0, dlon, depths, years, first_year, index, cache: RwLock::new(BTreeMap::new()) })
    }

    /// Depths of the levels (m, positive downwards).
    pub fn depths(&self) -> &[f64] { &self.depths }

    /// Whether a point (degrees) falls on the grid (cell centres plus half a cell).
    pub fn covers(&self, lat: f64, lon: f64) -> bool {
        let (y, x) = ((lat - self.lat0) / self.dlat, (lon - self.lon0) / self.dlon);
        y >= -0.5 && x >= -0.5 && y <= self.nlat as f64 - 0.5 && x <= self.nlon as f64 - 0.5
    }

    fn block(&self, f: Field, month: usize) -> Result<Arc<Vec<i16>>, String> {
        let key = (f, month);
        if let Some(b) = self.cache.read().unwrap_or_else(|p| p.into_inner()).get(&key) { return Ok(b.clone()); }
        let (off, len) = self.index[f.index() * self.months + month];
        let z = self.bytes.get(off as usize..off as usize + len as usize).ok_or("ocean block out of file")?;
        let raw = miniz_oxide::inflate::decompress_to_vec_zlib(z).map_err(|e| format!("ocean block: {e:?}"))?;
        if raw.len() != self.nlat * self.nlon * self.nlev * 2 { return Err("ocean block size".into()); }
        let v: Arc<Vec<i16>> = Arc::new(raw.as_chunks::<2>().0.iter().map(|b| i16::from_le_bytes(*b)).collect());
        self.cache.write().unwrap_or_else(|p| p.into_inner()).insert(key, v.clone());
        Ok(v)
    }

    /// Profile of a field at a point (degrees) for a month (1–12): (depth m, value) down to the sea
    /// floor; bilinear between the four surrounding cells, weighting only those with water at each
    /// level. Empty on land or outside the grid.
    pub fn profile(&self, f: Field, month: u32, lat: f64, lon: f64) -> Vec<(f64, f64)> {
        let m = (month.clamp(1, 12) - 1) as usize % self.months.max(1);
        let Ok(b) = self.block(f, m) else { return vec![] };
        let (y, x) = ((lat - self.lat0) / self.dlat, (lon - self.lon0) / self.dlon);
        if y < -0.5 || x < -0.5 || y > self.nlat as f64 - 0.5 || x > self.nlon as f64 - 0.5 { return vec![]; }
        let (j0, i0) = (y.floor().max(0.0) as usize, x.floor().max(0.0) as usize);
        let (fy, fx) = ((y - j0 as f64).clamp(0.0, 1.0), (x - i0 as f64).clamp(0.0, 1.0));
        let mut out = Vec::new();
        for k in 0..self.nlev {
            let (mut sum, mut wsum) = (0.0, 0.0);
            for (dj, di, w) in [(0, 0, (1.0 - fy) * (1.0 - fx)), (0, 1, (1.0 - fy) * fx), (1, 0, fy * (1.0 - fx)), (1, 1, fy * fx)] {
                let (j, i) = ((j0 + dj).min(self.nlat - 1), (i0 + di).min(self.nlon - 1));
                let v = b[(j * self.nlon + i) * self.nlev + k];
                if v != NODATA && w > 0.0 { sum += w * f.decode(v); wsum += w; }
            }
            // Below the sea floor of every surrounding cell, or under half the weight in water: stop.
            if wsum < 0.5 { break; }
            out.push((self.depths[k], sum / wsum));
        }
        out
    }

    /// Value at a depth (m, positive down), linear between levels, held below the deepest level
    /// with water and above the first.
    pub fn value(&self, f: Field, month: u32, lat: f64, lon: f64, depth: f64) -> Option<f64> {
        let p = self.profile(f, month, lat, lon);
        let first = *p.first()?;
        if depth <= first.0 { return Some(first.1); }
        for w in p.windows(2) {
            if depth <= w[1].0 { return Some(w[0].1 + (depth - w[0].0) / (w[1].0 - w[0].0) * (w[1].1 - w[0].1)); }
        }
        p.last().map(|l| l.1)
    }
}

/// Sound speed for the sonars of the engine (lot P4.6): lat, lon in radians.
impl storm_core::acoustic::OceanEnv for Ocean {
    fn profile(&self, lat: f64, lon: f64, month: u32) -> Vec<(f64, f64)> {
        Ocean::profile(self, Field::SoundSpeed, month, lat / storm_core::math::DEG, lon / storm_core::math::DEG)
    }
    fn identity(&self) -> u64 { self.id }
}

/// The ocean climatologies of a data folder (`ocean/*-sound.stoc`, by file name): a point is
/// answered by the first sea whose grid covers it and has water there.
pub struct Oceans {
    seas: Vec<(String, Ocean)>,
    /// Identity of the set, computed once at opening (see `Ocean::id`).
    id: u64,
}

impl Oceans {
    /// One sea: the identity of its file (so its precomputed tables stay valid); several: a hash
    /// of their identities in file order.
    fn identity_of(seas: &[(String, Ocean)]) -> u64 {
        use storm_core::acoustic::OceanEnv;
        if let [(_, o)] = seas { return o.identity(); }
        let ids: Vec<u8> = seas.iter().flat_map(|(_, o)| o.identity().to_le_bytes()).collect();
        storm_core::acoustic::fnv1a(&ids)
    }

    /// Opens every `<dir>/ocean/*-sound.stoc`; an error if there is none or one fails to open.
    pub fn open_dir(dir: impl AsRef<Path>) -> Result<Oceans, String> {
        let mut paths = Self::files(dir, "stoc");
        if paths.is_empty() { return Err("no ocean climatology (ocean/*-sound.stoc)".into()); }
        paths.sort();
        let mut seas = Vec::with_capacity(paths.len());
        for p in paths {
            let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("").trim_end_matches("-sound.stoc").to_string();
            seas.push((name, Ocean::open(&p)?));
        }
        let id = Self::identity_of(&seas);
        Ok(Oceans { seas, id })
    }

    /// `<dir>/ocean/*-sound.<ext>`, unsorted.
    pub fn files(dir: impl AsRef<Path>, ext: &str) -> Vec<std::path::PathBuf> {
        let suffix = format!("-sound.{ext}");
        std::fs::read_dir(dir.as_ref().join("ocean")).map(|it| {
            it.filter_map(|e| e.ok().map(|e| e.path()))
                .filter(|p| p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.ends_with(&suffix)))
                .collect()
        }).unwrap_or_default()
    }

    /// Names of the seas (`baltic`, `black-sea`…), in file order.
    pub fn names(&self) -> Vec<&str> { self.seas.iter().map(|s| s.0.as_str()).collect() }

    /// The sea whose grid covers a point (degrees).
    pub fn sea_at(&self, lat: f64, lon: f64) -> Option<(&str, &Ocean)> {
        self.seas.iter().find(|s| s.1.covers(lat, lon)).map(|s| (s.0.as_str(), &s.1))
    }

    /// Profile of a field at a point (degrees): see [`Ocean::profile`].
    pub fn profile(&self, f: Field, month: u32, lat: f64, lon: f64) -> Vec<(f64, f64)> {
        for (_, o) in &self.seas {
            if o.covers(lat, lon) {
                let p = o.profile(f, month, lat, lon);
                if !p.is_empty() { return p; }
            }
        }
        Vec::new()
    }
}

impl storm_core::acoustic::OceanEnv for Oceans {
    fn profile(&self, lat: f64, lon: f64, month: u32) -> Vec<(f64, f64)> {
        Oceans::profile(self, Field::SoundSpeed, month, lat / storm_core::math::DEG, lon / storm_core::math::DEG)
    }
    /// One sea: the identity of its file (so its precomputed tables stay valid); several: a hash
    /// of their identities in file order.
    fn identity(&self) -> u64 { self.id }
}

/// Lot V0e: the ocean climatologies of a data folder with their precomputed sonar tables, read
/// once and shared by every engine of the application (new games, loaded saves, replays): the
/// tables are pure functions of the ocean data, so sharing them changes no result.
pub struct SharedOcean {
    pub oceans: Arc<Oceans>,
    /// Acoustic resource holding the climatology and the imported tables; give each engine a
    /// clone (`Engine::set_acoustics`): the clones share the memo.
    pub acoustics: storm_core::engine::sense::Acoustics,
    /// Each table file (`ocean/*-sound.stl`, by name): tables imported, or why it was not used.
    pub tables: Vec<(String, Result<usize, String>)>,
}

impl SharedOcean {
    /// Opens the climatologies of `dir` and imports its table files (in name order).
    pub fn open(dir: impl AsRef<Path>) -> Result<SharedOcean, String> {
        let dir = dir.as_ref();
        let oceans = Arc::new(Oceans::open_dir(dir)?);
        let acoustics = storm_core::engine::sense::Acoustics::new(oceans.clone() as Arc<dyn storm_core::acoustic::OceanEnv>);
        let mut paths = Oceans::files(dir, "stl");
        paths.sort();
        let tables = paths.iter().map(|p| {
            let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            (name, std::fs::read(p).map_err(|e| e.to_string()).and_then(|b| acoustics.import(&b)))
        }).collect();
        Ok(SharedOcean { oceans, acoustics, tables })
    }
}

/// Files the shared ocean data was read from: path, size and modification time of every
/// climatology and table file, in path order (the data is read again when this changes).
type OceanStamp = Vec<(std::path::PathBuf, u64, Option<std::time::SystemTime>)>;

fn ocean_stamp(dir: &Path) -> OceanStamp {
    let mut paths = Oceans::files(dir, "stoc");
    paths.extend(Oceans::files(dir, "stl"));
    paths.sort();
    paths.into_iter().map(|p| {
        let m = std::fs::metadata(&p).ok();
        let (len, modified) = (m.as_ref().map_or(0, |m| m.len()), m.and_then(|m| m.modified().ok()));
        (p, len, modified)
    }).collect()
}

/// Lot V0e: cache of the shared ocean data of one data folder, kept between two loads.
pub struct OceanCache {
    slot: std::sync::Mutex<Option<(std::path::PathBuf, OceanStamp, Arc<SharedOcean>)>>,
}

impl Default for OceanCache {
    fn default() -> Self { Self::new() }
}

impl OceanCache {
    pub const fn new() -> OceanCache { OceanCache { slot: std::sync::Mutex::new(None) } }

    /// The ocean data of `dir`, and whether it was read just now (`false`: kept from an earlier
    /// call with the same folder and the same files). `None` without ocean data (nothing kept).
    pub fn get(&self, dir: impl AsRef<Path>) -> Option<(Arc<SharedOcean>, bool)> {
        let dir = dir.as_ref();
        let stamp = ocean_stamp(dir);
        let mut slot = self.slot.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some((d, s, shared)) = slot.as_ref()
            && d.as_path() == dir && *s == stamp
        {
            return Some((shared.clone(), false));
        }
        // The old data is let go before the new is read (memory), then replaced.
        *slot = None;
        let shared = Arc::new(SharedOcean::open(dir).ok()?);
        *slot = Some((dir.to_path_buf(), stamp, shared.clone()));
        Some((shared, true))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 2 x 2 grid, 3 levels, 1 month; the north-east cell is land.
    fn file() -> Vec<u8> { file_at(54.0, 18.0) }

    /// The same grid with its south-west cell centre at (`lat0`, `lon0`) degrees.
    fn file_at(lat0: f64, lon0: f64) -> Vec<u8> {
        let (nlat, nlon, nlev) = (2u32, 2u32, 3u32);
        let mut b = MAGIC.to_vec();
        for v in [1u32, 1, nlat, nlon, nlev] { b.extend(v.to_le_bytes()); }
        for v in [lat0, 0.05, lon0, 0.05] { b.extend(v.to_le_bytes()); }
        for v in [0.5f32, 50.0, 100.0] { b.extend(v.to_le_bytes()); }
        for v in [10u32, 2014] { b.extend(v.to_le_bytes()); }
        let cells: [[i16; 3]; 4] = [[600, 700, 900], [800, 900, i16::MIN], [600, 700, 900], [i16::MIN; 3]];
        let block = |scale: i16| -> Vec<u8> {
            let raw: Vec<u8> = cells.iter().flatten().flat_map(|&v| (if v == i16::MIN { v } else { v / scale }).to_le_bytes()).collect();
            miniz_oxide::deflate::compress_to_vec_zlib(&raw, 6)
        };
        let blocks = [block(1), block(1), block(1)];
        let mut at = b.len() as u64 + 3 * 12;
        for z in &blocks { b.extend(at.to_le_bytes()); b.extend((z.len() as u32).to_le_bytes()); at += z.len() as u64; }
        for z in blocks { b.extend(z); }
        b
    }

    /// Lot V0e: the shared ocean data is read once per folder, kept while its files stay the
    /// same, read again when one changes, and gives the same losses as data read on its own.
    #[test]
    fn ocean_cache_keeps_the_tables_until_the_files_change() {
        use storm_core::engine::sense::Acoustics;
        let dir = std::env::temp_dir().join(format!("storm-ocean-cache-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("ocean")).unwrap();
        // Grid around the centre of the 0.25° cell (54.125°, 18.125°) of the tables.
        std::fs::write(dir.join("ocean/test-sound.stoc"), file_at(54.1, 18.1)).unwrap();
        let env = || Arc::new(Oceans::open_dir(&dir).unwrap()) as Arc<dyn storm_core::acoustic::OceanEnv>;
        let deg = storm_core::math::DEG;
        let build = Acoustics::new(env());
        let keys = build.cell_keys(Acoustics::cell(54.1 * deg, 18.1 * deg), 0, 40.0);
        assert!(!keys.is_empty());
        let n = build.precompute(&keys);
        std::fs::write(dir.join("ocean/test-sound.stl"), build.export()).unwrap();

        let cache = OceanCache::new();
        let (a, fresh) = cache.get(&dir).unwrap();
        assert!(fresh);
        assert_eq!(a.tables, vec![("test-sound.stl".to_string(), Ok(n))]);
        let (b, fresh) = cache.get(&dir).unwrap();
        assert!(!fresh && Arc::ptr_eq(&a, &b));
        // Same losses as tables computed on demand by an acoustic resource of its own.
        let lazy = Acoustics::new(env());
        let tl = |ac: &Acoustics| ac.tl(54.1 * deg, 18.1 * deg, 1, 20.0, 30.0, 1, 2.0, 5_000.0);
        assert_eq!(tl(&b.acoustics).to_bits(), tl(&lazy).to_bits());
        // A changed table file: read again.
        std::fs::write(dir.join("ocean/test-sound.stl"), b"not tables").unwrap();
        let (c, fresh) = cache.get(&dir).unwrap();
        assert!(fresh && !Arc::ptr_eq(&a, &c));
        assert!(c.tables[0].1.is_err());
        // No ocean data: nothing.
        assert!(cache.get(dir.join("none")).is_none());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn profiles_weight_wet_cells_and_stop_at_the_floor() {
        let p = std::env::temp_dir().join(format!("storm-ocean-{}.stoc", std::process::id()));
        std::fs::write(&p, file()).unwrap();
        let o = Ocean::open(&p).unwrap();
        // South-west cell centre: its own profile, 1430, 1435, 1445 m/s.
        let pr = o.profile(Field::SoundSpeed, 1, 54.0, 18.0);
        assert_eq!(pr, vec![(0.5, 1430.0), (50.0, 1435.0), (100.0, 1445.0)]);
        // Between the two western cells (both wet): same values.
        let v = o.value(Field::SoundSpeed, 1, 54.025, 18.0, 25.0).unwrap();
        assert!((v - (1430.0 + 24.5 / 49.5 * 5.0)).abs() < 1e-9, "{v}");
        // Halfway between the south cells: the south-east one has no water at 100 m.
        let pr = o.profile(Field::SoundSpeed, 1, 54.0, 18.025);
        assert!((pr[0].1 - 1435.0).abs() < 1e-9);
        assert_eq!(pr.len(), 3);
        assert!(pr[2].0 == 100.0 && (pr[2].1 - 1445.0).abs() < 1e-9);
        // Outside the grid: nothing.
        assert!(o.profile(Field::SoundSpeed, 1, 60.0, 18.0).is_empty());
        std::fs::remove_file(p).unwrap();
    }

    /// Two seas in one folder: each point is answered by the sea that covers it.
    #[test]
    fn oceans_answer_from_the_sea_that_covers_the_point() {
        use storm_core::acoustic::OceanEnv;
        let dir = std::env::temp_dir().join(format!("storm-oceans-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("ocean")).unwrap();
        let north = file();
        // Same grid moved to 43 N, 32 E: patch lat0 and lon0 (after magic and five u32).
        let mut south = file();
        south[28..36].copy_from_slice(&43.0f64.to_le_bytes());
        south[44..52].copy_from_slice(&32.0f64.to_le_bytes());
        std::fs::write(dir.join("ocean").join("baltic-sound.stoc"), &north).unwrap();
        std::fs::write(dir.join("ocean").join("black-sea-sound.stoc"), &south).unwrap();
        std::fs::write(dir.join("ocean").join("notes.txt"), b"x").unwrap();
        let o = Oceans::open_dir(&dir).unwrap();
        assert_eq!(o.names(), vec!["baltic", "black-sea"]);
        assert_eq!(o.sea_at(54.0, 18.0).map(|s| s.0), Some("baltic"));
        assert_eq!(o.sea_at(43.0, 32.0).map(|s| s.0), Some("black-sea"));
        assert!(o.sea_at(48.0, 25.0).is_none());
        assert_eq!(o.profile(Field::SoundSpeed, 1, 43.0, 32.0), vec![(0.5, 1430.0), (50.0, 1435.0), (100.0, 1445.0)]);
        assert!(o.profile(Field::SoundSpeed, 1, 48.0, 25.0).is_empty());
        let one = Ocean::open(dir.join("ocean").join("baltic-sound.stoc")).unwrap();
        assert_ne!(o.identity(), one.identity());
        std::fs::remove_file(dir.join("ocean").join("black-sea-sound.stoc")).unwrap();
        let single = Oceans::open_dir(&dir).unwrap();
        assert_eq!(single.identity(), one.identity());
        std::fs::remove_dir_all(&dir).unwrap();
        assert!(Oceans::open_dir(&dir).is_err());
    }

}
