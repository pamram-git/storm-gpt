//! Land data for the engine (lot P3.5): bare-earth relief and land cover on top of the
//! surface relief of P2.
//!
//! A theatre folder holds:
//! - `terrain/` surface relief (Copernicus DEM: tree tops and roofs), levels 0 to 2 (P2);
//! - `bare/` bare-earth relief (FABDEM), levels 0 and 1, combat zone only;
//! - `landcover/L0/` ESA WorldCover class per 1 arc-second pixel, stored as int16 in the same
//!   cell format (see `terrain`).
//!
//! Ground vehicles read the bare earth at 3″ where it exists (the surface relief elsewhere) and
//! the cover of the pixel they are in. A ground-level line of sight sees the bare earth plus the
//! typical obstacle height of the cover (`Cover::obstacle_height`).

use crate::terrain::{Terrain, TerrainError};
use std::path::Path;
use storm_core::ground::{Cover, Land};
use storm_core::math::PI;

/// Bare earth, cover and surface relief of a theatre.
pub struct GeoLand {
    surface: Terrain,
    bare: Option<Terrain>,
    cover: Option<Terrain>,
}

const DEG: f64 = 180.0 / PI;

impl GeoLand {
    /// Opens `root/terrain` (required), `root/bare` and `root/landcover` (optional).
    /// `capacity`: decoded tiles kept per grid (112.5 KiB each).
    pub fn open(root: impl AsRef<Path>, capacity: usize) -> Result<GeoLand, TerrainError> {
        let root = root.as_ref();
        let opt = |d: &str| if root.join(d).is_dir() { Terrain::open(root.join(d), capacity).ok() } else { None };
        Ok(GeoLand { surface: Terrain::open(root.join("terrain"), capacity)?, bare: opt("bare"), cover: opt("landcover") })
    }

    pub fn has_bare(&self) -> bool { self.bare.is_some() }
    pub fn has_cover(&self) -> bool { self.cover.is_some() }
    pub fn surface(&self) -> &Terrain { &self.surface }

    /// Bare-earth height (m) at a point in degrees: 3″ then 1″ bare earth, else the surface relief.
    pub fn bare_height(&self, lat_deg: f64, lon_deg: f64) -> f64 {
        if let Some(b) = &self.bare {
            for l in [1u8, 0] {
                if let Some(h) = b.height_at(l, lat_deg, lon_deg) { return h; }
            }
        }
        for l in [1u8, 2, 0] {
            if let Some(h) = self.surface.height_at(l, lat_deg, lon_deg) { return h; }
        }
        0.0
    }

    /// Land cover of the 1″ pixel containing a point in degrees (nearest pixel, no blending).
    pub fn cover_at(&self, lat_deg: f64, lon_deg: f64) -> Cover {
        let Some(c) = &self.cover else { return Cover::Unknown };
        let (j, i) = ((lat_deg * 3600.0).floor() as i64, (lon_deg * 3600.0).floor() as i64);
        c.sample(0, j, i).map(|v| Cover::from_worldcover(v.clamp(0, 255) as u8)).unwrap_or(Cover::Unknown)
    }

    /// Height (m) a ground-level line of sight meets: bare earth plus the cover's obstacle height.
    pub fn ground_surface(&self, lat_deg: f64, lon_deg: f64) -> f64 {
        self.bare_height(lat_deg, lon_deg) + self.cover_at(lat_deg, lon_deg).obstacle_height()
    }
}

impl Land for GeoLand {
    fn elevation(&self, lat: f64, lon: f64) -> f64 { self.bare_height(lat * DEG, lon * DEG) }
    fn cover(&self, lat: f64, lon: f64) -> Cover { self.cover_at(lat * DEG, lon * DEG) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::terrain::{cell_name, write_cell};

    #[test]
    fn bare_first_cover_by_pixel() {
        let d = std::env::temp_dir().join(format!("storm-land-{}", std::process::id()));
        for sub in ["terrain/L2", "bare/L1", "landcover/L0"] { std::fs::create_dir_all(d.join(sub)).unwrap(); }
        write_cell(&d.join("terrain/L2").join(cell_name(54, 20)), 2, 54, 20, &vec![30i16; 240 * 240]).unwrap();
        write_cell(&d.join("terrain/L2").join(cell_name(55, 20)), 2, 55, 20, &vec![40i16; 240 * 240]).unwrap();
        write_cell(&d.join("bare/L1").join(cell_name(54, 20)), 1, 54, 20, &vec![12i16; 1200 * 1200]).unwrap();
        // Cover: forest in the north half of the cell, water in the south half.
        let mut c = vec![80i16; 3600 * 3600];
        for v in c.iter_mut().take(1800 * 3600) { *v = 10; }
        write_cell(&d.join("landcover/L0").join(cell_name(54, 20)), 0, 54, 20, &c).unwrap();
        let g = GeoLand::open(&d, 16).unwrap();
        assert!(g.has_bare() && g.has_cover());
        assert_eq!(g.bare_height(54.5, 20.5), 12.0);
        assert_eq!(g.bare_height(55.5, 20.5), 40.0); // no bare earth there: surface relief
        assert_eq!(g.cover_at(54.75, 20.5), Cover::Tree);
        assert_eq!(g.cover_at(54.25, 20.5), Cover::Water);
        assert_eq!(g.cover_at(56.5, 20.5), Cover::Unknown);
        assert_eq!(g.ground_surface(54.75, 20.5), 27.0);
        assert_eq!(g.elevation(54.5 / DEG, 20.5 / DEG), 12.0);
        std::fs::remove_dir_all(d).unwrap();
    }
}
