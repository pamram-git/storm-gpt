//! Monthly ocean climatology of the Baltic (lot P3.8): sound speed, temperature and salinity
//! profiles on a grid of about 5 km and 25 levels, built by `tools/geo/build_ocean_grid.py` from
//! the Copernicus Marine Baltic reanalysis (2014–2023 means). File layout: see that script.
//! Months decode on first use and stay in memory (about 5 MB per field and month).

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
        Ok(Ocean { bytes, months, nlat, nlon, nlev, lat0, dlat, lon0, dlon, depths, years, first_year, index, cache: RwLock::new(BTreeMap::new()) })
    }

    /// Depths of the levels (m, positive downwards).
    pub fn depths(&self) -> &[f64] { &self.depths }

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
    fn identity(&self) -> u64 { storm_core::acoustic::fnv1a(&self.bytes) }
}


#[cfg(test)]
mod tests {
    use super::*;

    /// A 2 x 2 grid, 3 levels, 1 month; the north-east cell is land.
    fn file() -> Vec<u8> {
        let (nlat, nlon, nlev) = (2u32, 2u32, 3u32);
        let mut b = MAGIC.to_vec();
        for v in [1u32, 1, nlat, nlon, nlev] { b.extend(v.to_le_bytes()); }
        for v in [54.0f64, 0.05, 18.0, 0.05] { b.extend(v.to_le_bytes()); }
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
}
