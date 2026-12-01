//! SGP4/SDP4 orbit propagation from two-line element sets (P11.2).
//!
//! Port of David Vallado's reference implementation ("Revisiting Spacetrack Report #3",
//! AIAA 2006-6753, `sgp4unit.cpp`), following Brandon Rhodes' Python translation (`python-sgp4`,
//! MIT licence). WGS-72 constants and the "improved" operation mode, as in the published
//! verification set (`SGP4-VER.TLE` / `tcppver.out`).
//!
//! Engine rules: all transcendental functions go through `crate::math` (pure-Rust libm), so the
//! result is identical bit for bit on every platform and thread count. The deep-space resonance
//! integrator restarts from the epoch on every call (720-minute steps), which gives exactly the
//! values the stateful reference would give, without any mutable state.

use crate::math::{atan2, cos, fmod, pow, sin, sqrt, PI, TAU};

/// WGS-72 gravity model (the one the TLEs are fitted with).
const RADIUS_EARTH_KM: f64 = 6378.135;
const MU: f64 = 398600.8;
const J2: f64 = 0.001082616;
const J3: f64 = -0.00000253881;
const J4: f64 = -0.00000165597;
const J3OJ2: f64 = J3 / J2;
const X2O3: f64 = 2.0 / 3.0;
const DEG2RAD: f64 = PI / 180.0;
/// Earth rotation rate (rad/min), as written in the reference code.
#[allow(clippy::excessive_precision)]
const RPTIM: f64 = 4.37526908801129966e-3;

fn xke() -> f64 { 60.0 / sqrt(RADIUS_EARTH_KM * RADIUS_EARTH_KM * RADIUS_EARTH_KM / MU) }

/// C `fmod` semantics (sign of the dividend), as in the reference code.
#[inline] fn fm(x: f64) -> f64 { fmod(x, TAU) }

/// Propagation failure codes of the reference implementation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sgp4Error {
    /// 1: mean eccentricity out of range.
    MeanEccentricity = 1,
    /// 2: mean motion below zero.
    MeanMotion = 2,
    /// 3: perturbed eccentricity out of range.
    PerturbedEccentricity = 3,
    /// 4: semi-latus rectum below zero.
    SemiLatusRectum = 4,
    /// 6: the satellite has decayed (radius below one Earth radius).
    Decayed = 6,
}

/// TLE parse error.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TleError(pub String);

/// An initialised satellite record.
#[derive(Clone, Debug, Default)]
pub struct Satrec {
    pub satnum: u32,
    /// Destroyed in the scenario (lot P11.8): no position any more.
    pub lost: bool,
    /// Epoch as a Julian date, split for precision (whole days + fraction).
    pub epoch_jd: f64,
    pub epoch_fr: f64,
    pub bstar: f64,
    pub ecco: f64,
    pub argpo: f64,
    pub inclo: f64,
    pub mo: f64,
    pub no_kozai: f64,
    pub nodeo: f64,
    pub no_unkozai: f64,
    deep: bool,
    isimp: bool,
    aycof: f64, con41: f64, cc1: f64, cc4: f64, cc5: f64, d2: f64, d3: f64, d4: f64,
    delmo: f64, eta: f64, argpdot: f64, omgcof: f64, sinmao: f64, t2cof: f64, t3cof: f64,
    t4cof: f64, t5cof: f64, x1mth2: f64, x7thm1: f64, mdot: f64, nodedot: f64, xlcof: f64,
    xmcof: f64, nodecf: f64,
    irez: i32,
    d2201: f64, d2211: f64, d3210: f64, d3222: f64, d4410: f64, d4422: f64, d5220: f64,
    d5232: f64, d5421: f64, d5433: f64, dedt: f64, del1: f64, del2: f64, del3: f64, didt: f64,
    dmdt: f64, dnodt: f64, domdt: f64,
    e3: f64, ee2: f64, peo: f64, pgho: f64, pho: f64, pinco: f64, plo: f64, se2: f64, se3: f64,
    sgh2: f64, sgh3: f64, sgh4: f64, sh2: f64, sh3: f64, si2: f64, si3: f64, sl2: f64, sl3: f64,
    sl4: f64, gsto: f64, xfact: f64, xgh2: f64, xgh3: f64, xgh4: f64, xh2: f64, xh3: f64,
    xi2: f64, xi3: f64, xl2: f64, xl3: f64, xl4: f64, xlamo: f64, zmol: f64, zmos: f64,
}

/// Julian date of a calendar date (Vallado `jday`), split into midnight + day fraction.
pub fn jday(year: i32, mon: u32, day: u32, hr: u32, minute: u32, sec: f64) -> (f64, f64) {
    let (y, m) = (year as f64, mon as f64);
    let jd = 367.0 * y - ((7.0 * (y + ((m + 9.0) / 12.0).floor())) * 0.25).floor()
        + (275.0 * m / 9.0).floor() + day as f64 + 1721013.5;
    let fr = (sec + minute as f64 * 60.0 + hr as f64 * 3600.0) / 86400.0;
    (jd, fr)
}

/// Greenwich mean sidereal time (rad) at a UT1 Julian date (IAU-82, Vallado `gstime`).
pub fn gstime(jdut1: f64) -> f64 {
    let tut1 = (jdut1 - 2451545.0) / 36525.0;
    let temp = -6.2e-6 * tut1 * tut1 * tut1 + 0.093104 * tut1 * tut1
        + (876600.0 * 3600.0 + 8640184.812866) * tut1 + 67310.54841;
    let mut t = fm(temp * DEG2RAD / 240.0);
    if t < 0.0 { t += TAU; }
    t
}

fn field(s: &str, a: usize, b: usize) -> Result<&str, TleError> {
    s.get(a..b).ok_or_else(|| TleError(format!("ligne trop courte : {s}")))
}
fn num(s: &str) -> Result<f64, TleError> {
    let t = s.trim();
    if t.is_empty() { return Ok(0.0); }
    t.parse::<f64>().map_err(|_| TleError(format!("nombre illisible : « {s} »")))
}
/// TLE "assumed decimal point" field such as ` 28098-4` → 0.28098e-4.
fn implied(s: &str) -> Result<f64, TleError> {
    let s = s.trim_end();
    if s.trim().is_empty() { return Ok(0.0); }
    let b = s.as_bytes();
    let n = b.len();
    if n < 3 { return Err(TleError(format!("champ illisible : « {s} »"))); }
    let mant = &s[..n - 2];
    let exp = &s[n - 2..];
    let (sign, digits) = match mant.as_bytes()[0] { b'-' => (-1.0, &mant[1..]), b'+' | b' ' => (1.0, &mant[1..]), _ => (1.0, mant) };
    let m = num(&format!("0.{}", digits.trim()))?;
    let e: i32 = exp.trim().replace('+', "").parse().map_err(|_| TleError(format!("exposant illisible : « {s} »")))?;
    Ok(sign * m * pow(10.0, e as f64))
}

impl Satrec {
    /// Parses and initialises a two-line element set.
    pub fn from_tle(line1: &str, line2: &str) -> Result<Satrec, TleError> {
        let l1 = line1.trim_end();
        let l2 = line2.trim_end();
        if !l1.starts_with("1 ") || l1.len() < 64 { return Err(TleError(format!("ligne 1 invalide : {l1}"))); }
        if !l2.starts_with("2 ") || l2.len() < 63 { return Err(TleError(format!("ligne 2 invalide : {l2}"))); }
        let satnum: u32 = field(l1, 2, 7)?.trim().parse().map_err(|_| TleError(format!("unreadable satellite number: {l1}")))?;
        let yy = num(field(l1, 18, 20)?)? as i32;
        let epochdays = num(field(l1, 20, 32)?)?;
        let bstar = implied(field(l1, 53, 61)?)?;
        let inclo = num(field(l2, 8, 16)?)? * DEG2RAD;
        let nodeo = num(field(l2, 17, 25)?)? * DEG2RAD;
        let ecco = num(&format!("0.{}", field(l2, 26, 33)?.replace(' ', "0")))?;
        let argpo = num(field(l2, 34, 42)?)? * DEG2RAD;
        let mo = num(field(l2, 43, 51)?)? * DEG2RAD;
        let no_rev_day = num(field(l2, 52, 63)?)?;
        let year = if yy < 57 { yy + 2000 } else { yy + 1900 };
        let (epoch_jd, epoch_fr) = epoch_from_days(year, epochdays);
        let no_kozai = no_rev_day / (1440.0 / TAU);
        let mut s = Satrec { satnum, epoch_jd, epoch_fr, bstar, ecco, argpo, inclo, mo, no_kozai, nodeo, ..Default::default() };
        s.init(epoch_jd + epoch_fr - 2433281.5);
        Ok(s)
    }

    /// Builds a record from mean elements (for satellites without public elements): epoch as a
    /// Julian date (split), angles in radians, mean motion in rad/min, no drag.
    #[allow(clippy::too_many_arguments)]
    pub fn from_elements(epoch_jd: f64, epoch_fr: f64, ecco: f64, inclo: f64, nodeo: f64, argpo: f64, mo: f64, no_kozai: f64) -> Satrec {
        let mut s = Satrec { satnum: 0, epoch_jd, epoch_fr, bstar: 0.0, ecco, argpo, inclo, mo, no_kozai, nodeo, ..Default::default() };
        s.init(epoch_jd + epoch_fr - 2433281.5);
        s
    }

    /// Orbital period (s) from the un-Kozai'd mean motion.
    pub fn period_s(&self) -> f64 { TAU / self.no_unkozai * 60.0 }

    /// `sgp4init`: `epoch` in days since 1949 December 31 00:00 UT.
    fn init(&mut self, epoch: f64) {
        let xke = xke();
        let temp4 = 1.5e-12;
        let ss = 78.0 / RADIUS_EARTH_KM + 1.0;
        let qzms2ttemp = (120.0 - 78.0) / RADIUS_EARTH_KM;
        let qzms2t = qzms2ttemp * qzms2ttemp * qzms2ttemp * qzms2ttemp;

        // initl
        let eccsq = self.ecco * self.ecco;
        let omeosq = 1.0 - eccsq;
        let rteosq = sqrt(omeosq);
        let cosio = cos(self.inclo);
        let cosio2 = cosio * cosio;
        let ak = pow(xke / self.no_kozai, X2O3);
        let d1 = 0.75 * J2 * (3.0 * cosio2 - 1.0) / (rteosq * omeosq);
        let mut del = d1 / (ak * ak);
        let adel = ak * (1.0 - del * del - del * (1.0 / 3.0 + 134.0 * del * del / 81.0));
        del = d1 / (adel * adel);
        self.no_unkozai = self.no_kozai / (1.0 + del);
        let ao = pow(xke / self.no_unkozai, X2O3);
        let sinio = sin(self.inclo);
        let po = ao * omeosq;
        let con42 = 1.0 - 5.0 * cosio2;
        self.con41 = -con42 - cosio2 - cosio2;
        let posq = po * po;
        let rp = ao * (1.0 - self.ecco);
        self.gsto = gstime(epoch + 2433281.5);

        if omeosq >= 0.0 || self.no_unkozai >= 0.0 {
            self.isimp = rp < 220.0 / RADIUS_EARTH_KM + 1.0;
            let mut sfour = ss;
            let mut qzms24 = qzms2t;
            let perige = (rp - 1.0) * RADIUS_EARTH_KM;
            if perige < 156.0 {
                sfour = perige - 78.0;
                if perige < 98.0 { sfour = 20.0; }
                let q = (120.0 - sfour) / RADIUS_EARTH_KM;
                qzms24 = q * q * q * q;
                sfour = sfour / RADIUS_EARTH_KM + 1.0;
            }
            let pinvsq = 1.0 / posq;
            let tsi = 1.0 / (ao - sfour);
            self.eta = ao * self.ecco * tsi;
            let etasq = self.eta * self.eta;
            let eeta = self.ecco * self.eta;
            let psisq = (1.0 - etasq).abs();
            let coef = qzms24 * pow(tsi, 4.0);
            let coef1 = coef / pow(psisq, 3.5);
            let cc2 = coef1 * self.no_unkozai * (ao * (1.0 + 1.5 * etasq + eeta * (4.0 + etasq))
                + 0.375 * J2 * tsi / psisq * self.con41 * (8.0 + 3.0 * etasq * (8.0 + etasq)));
            self.cc1 = self.bstar * cc2;
            let mut cc3 = 0.0;
            if self.ecco > 1.0e-4 { cc3 = -2.0 * coef * tsi * J3OJ2 * self.no_unkozai * sinio / self.ecco; }
            self.x1mth2 = 1.0 - cosio2;
            self.cc4 = 2.0 * self.no_unkozai * coef1 * ao * omeosq * (self.eta * (2.0 + 0.5 * etasq) + self.ecco * (0.5 + 2.0 * etasq)
                - J2 * tsi / (ao * psisq) * (-3.0 * self.con41 * (1.0 - 2.0 * eeta + etasq * (1.5 - 0.5 * eeta))
                + 0.75 * self.x1mth2 * (2.0 * etasq - eeta * (1.0 + etasq)) * cos(2.0 * self.argpo)));
            self.cc5 = 2.0 * coef1 * ao * omeosq * (1.0 + 2.75 * (etasq + eeta) + eeta * etasq);
            let cosio4 = cosio2 * cosio2;
            let temp1 = 1.5 * J2 * pinvsq * self.no_unkozai;
            let temp2 = 0.5 * temp1 * J2 * pinvsq;
            let temp3 = -0.46875 * J4 * pinvsq * pinvsq * self.no_unkozai;
            self.mdot = self.no_unkozai + 0.5 * temp1 * rteosq * self.con41 + 0.0625 * temp2 * rteosq * (13.0 - 78.0 * cosio2 + 137.0 * cosio4);
            self.argpdot = -0.5 * temp1 * con42 + 0.0625 * temp2 * (7.0 - 114.0 * cosio2 + 395.0 * cosio4) + temp3 * (3.0 - 36.0 * cosio2 + 49.0 * cosio4);
            let xhdot1 = -temp1 * cosio;
            self.nodedot = xhdot1 + (0.5 * temp2 * (4.0 - 19.0 * cosio2) + 2.0 * temp3 * (3.0 - 7.0 * cosio2)) * cosio;
            let xpidot = self.argpdot + self.nodedot;
            self.omgcof = self.bstar * cc3 * cos(self.argpo);
            self.xmcof = 0.0;
            if self.ecco > 1.0e-4 { self.xmcof = -X2O3 * coef * self.bstar / eeta; }
            self.nodecf = 3.5 * omeosq * xhdot1 * self.cc1;
            self.t2cof = 1.5 * self.cc1;
            self.xlcof = if (cosio + 1.0).abs() > 1.5e-12 {
                -0.25 * J3OJ2 * sinio * (3.0 + 5.0 * cosio) / (1.0 + cosio)
            } else {
                -0.25 * J3OJ2 * sinio * (3.0 + 5.0 * cosio) / temp4
            };
            self.aycof = -0.5 * J3OJ2 * sinio;
            let delmotemp = 1.0 + self.eta * cos(self.mo);
            self.delmo = delmotemp * delmotemp * delmotemp;
            self.sinmao = sin(self.mo);
            self.x7thm1 = 7.0 * cosio2 - 1.0;

            if TAU / self.no_unkozai >= 225.0 {
                self.deep = true;
                self.isimp = true;
                let tc = 0.0;
                let inclm = self.inclo;
                let c = self.dscom(epoch, self.ecco, self.argpo, tc, self.inclo, self.nodeo, self.no_unkozai);
                // dpper with init = 'y' leaves the elements unchanged.
                let (em, argpm, inclm2, mm, nm, nodem) = (c.em, 0.0, inclm, 0.0, c.nm, 0.0);
                self.dsinit(xke, &c, tc, self.mo, self.mdot, self.no_unkozai, self.nodeo, self.nodedot, xpidot, self.ecco, eccsq,
                    em, argpm, inclm2, mm, nm, nodem);
            }
            if !self.isimp {
                let cc1sq = self.cc1 * self.cc1;
                self.d2 = 4.0 * ao * tsi * cc1sq;
                let temp = self.d2 * tsi * self.cc1 / 3.0;
                self.d3 = (17.0 * ao + sfour) * temp;
                self.d4 = 0.5 * temp * ao * tsi * (221.0 * ao + 31.0 * sfour) * self.cc1;
                self.t3cof = self.d2 + 2.0 * cc1sq;
                self.t4cof = 0.25 * (3.0 * self.d3 + self.cc1 * (12.0 * self.d2 + 10.0 * cc1sq));
                self.t5cof = 0.2 * (3.0 * self.d4 + 12.0 * self.cc1 * self.d3 + 6.0 * self.d2 * self.d2 + 15.0 * cc1sq * (2.0 * self.d2 + cc1sq));
            }
        }
    }

    /// Position (km) and velocity (km/s) in the TEME frame, `tsince` minutes after the epoch.
    pub fn propagate(&self, tsince: f64) -> Result<([f64; 3], [f64; 3]), Sgp4Error> {
        if self.lost { return Err(Sgp4Error::Decayed); }
        let xke = xke();
        let temp4 = 1.5e-12;
        let vkmpersec = RADIUS_EARTH_KM * xke / 60.0;
        let t = tsince;
        let xmdf = self.mo + self.mdot * t;
        let argpdf = self.argpo + self.argpdot * t;
        let nodedf = self.nodeo + self.nodedot * t;
        let mut argpm = argpdf;
        let mut mm = xmdf;
        let t2 = t * t;
        let mut nodem = nodedf + self.nodecf * t2;
        let mut tempa = 1.0 - self.cc1 * t;
        let mut tempe = self.bstar * self.cc4 * t;
        let mut templ = self.t2cof * t2;
        if !self.isimp {
            let delomg = self.omgcof * t;
            let delmtemp = 1.0 + self.eta * cos(xmdf);
            let delm = self.xmcof * (delmtemp * delmtemp * delmtemp - self.delmo);
            let temp = delomg + delm;
            mm = xmdf + temp;
            argpm = argpdf - temp;
            let t3 = t2 * t;
            let t4 = t3 * t;
            tempa = tempa - self.d2 * t2 - self.d3 * t3 - self.d4 * t4;
            tempe += self.bstar * self.cc5 * (sin(mm) - self.sinmao);
            templ = templ + self.t3cof * t3 + t4 * (self.t4cof + t * self.t5cof);
        }
        let mut nm = self.no_unkozai;
        let mut em = self.ecco;
        let mut inclm = self.inclo;
        if self.deep {
            let r = self.dspace(t, em, argpm, inclm, mm, nodem, nm);
            em = r.0; argpm = r.1; inclm = r.2; mm = r.3; nodem = r.4; nm = r.5;
        }
        if nm <= 0.0 { return Err(Sgp4Error::MeanMotion); }
        let am = pow(xke / nm, X2O3) * tempa * tempa;
        nm = xke / pow(am, 1.5);
        em -= tempe;
        if !(-0.001..1.0).contains(&em) { return Err(Sgp4Error::MeanEccentricity); }
        if em < 1.0e-6 { em = 1.0e-6; }
        mm += self.no_unkozai * templ;
        let mut xlm = mm + argpm + nodem;
        nodem = fm(nodem);
        argpm = fm(argpm);
        xlm = fm(xlm);
        mm = fm(xlm - argpm - nodem);

        let sinim = sin(inclm);
        let cosim = cos(inclm);
        let mut ep = em;
        let mut xincp = inclm;
        let mut argpp = argpm;
        let mut nodep = nodem;
        let mut mp = mm;
        let mut sinip = sinim;
        let mut cosip = cosim;
        let (mut aycof, mut xlcof, mut con41, mut x1mth2, mut x7thm1) = (self.aycof, self.xlcof, self.con41, self.x1mth2, self.x7thm1);
        if self.deep {
            let r = self.dpper(t, self.inclo, ep, xincp, nodep, argpp, mp);
            ep = r.0; xincp = r.1; nodep = r.2; argpp = r.3; mp = r.4;
            if xincp < 0.0 { xincp = -xincp; nodep += PI; argpp -= PI; }
            if !(0.0..=1.0).contains(&ep) { return Err(Sgp4Error::PerturbedEccentricity); }
            sinip = sin(xincp);
            cosip = cos(xincp);
            aycof = -0.5 * J3OJ2 * sinip;
            xlcof = if (cosip + 1.0).abs() > 1.5e-12 {
                -0.25 * J3OJ2 * sinip * (3.0 + 5.0 * cosip) / (1.0 + cosip)
            } else {
                -0.25 * J3OJ2 * sinip * (3.0 + 5.0 * cosip) / temp4
            };
        }
        let axnl = ep * cos(argpp);
        let mut temp = 1.0 / (am * (1.0 - ep * ep));
        let aynl = ep * sin(argpp) + temp * aycof;
        let xl = mp + argpp + nodep + temp * xlcof * axnl;
        let u = fm(xl - nodep);
        let mut eo1 = u;
        let mut tem5: f64 = 9999.9;
        let mut ktr = 1;
        let (mut sineo1, mut coseo1) = (0.0, 0.0);
        while tem5.abs() >= 1.0e-12 && ktr <= 10 {
            sineo1 = sin(eo1);
            coseo1 = cos(eo1);
            tem5 = 1.0 - coseo1 * axnl - sineo1 * aynl;
            tem5 = (u - aynl * coseo1 + axnl * sineo1 - eo1) / tem5;
            if tem5.abs() >= 0.95 { tem5 = if tem5 > 0.0 { 0.95 } else { -0.95 }; }
            eo1 += tem5;
            ktr += 1;
        }
        let ecose = axnl * coseo1 + aynl * sineo1;
        let esine = axnl * sineo1 - aynl * coseo1;
        let el2 = axnl * axnl + aynl * aynl;
        let pl = am * (1.0 - el2);
        if pl < 0.0 { return Err(Sgp4Error::SemiLatusRectum); }
        let rl = am * (1.0 - ecose);
        let rdotl = sqrt(am) * esine / rl;
        let rvdotl = sqrt(pl) / rl;
        let betal = sqrt(1.0 - el2);
        temp = esine / (1.0 + betal);
        let sinu = am / rl * (sineo1 - aynl - axnl * temp);
        let cosu = am / rl * (coseo1 - axnl + aynl * temp);
        let mut su = atan2(sinu, cosu);
        let sin2u = (cosu + cosu) * sinu;
        let cos2u = 1.0 - 2.0 * sinu * sinu;
        temp = 1.0 / pl;
        let temp1 = 0.5 * J2 * temp;
        let temp2 = temp1 * temp;
        if self.deep {
            let cosisq = cosip * cosip;
            con41 = 3.0 * cosisq - 1.0;
            x1mth2 = 1.0 - cosisq;
            x7thm1 = 7.0 * cosisq - 1.0;
        }
        let mrt = rl * (1.0 - 1.5 * temp2 * betal * con41) + 0.5 * temp1 * x1mth2 * cos2u;
        su -= 0.25 * temp2 * x7thm1 * sin2u;
        let xnode = nodep + 1.5 * temp2 * cosip * sin2u;
        let xinc = xincp + 1.5 * temp2 * cosip * sinip * cos2u;
        let mvt = rdotl - nm * temp1 * x1mth2 * sin2u / xke;
        let rvdot = rvdotl + nm * temp1 * (x1mth2 * cos2u + 1.5 * con41) / xke;
        let (sinsu, cossu) = (sin(su), cos(su));
        let (snod, cnod) = (sin(xnode), cos(xnode));
        let (sini, cosi) = (sin(xinc), cos(xinc));
        let xmx = -snod * cosi;
        let xmy = cnod * cosi;
        let ux = xmx * sinsu + cnod * cossu;
        let uy = xmy * sinsu + snod * cossu;
        let uz = sini * sinsu;
        let vx = xmx * cossu - cnod * sinsu;
        let vy = xmy * cossu - snod * sinsu;
        let vz = sini * cossu;
        let mr = mrt * RADIUS_EARTH_KM;
        let r = [mr * ux, mr * uy, mr * uz];
        let v = [(mvt * ux + rvdot * vx) * vkmpersec, (mvt * uy + rvdot * vy) * vkmpersec, (mvt * uz + rvdot * vz) * vkmpersec];
        if mrt < 1.0 { return Err(Sgp4Error::Decayed); }
        Ok((r, v))
    }

    /// Lunar-solar periodics (`dpper`, init = 'n').
    #[allow(clippy::too_many_arguments)]
    fn dpper(&self, t: f64, _inclo: f64, mut ep: f64, mut inclp: f64, mut nodep: f64, mut argpp: f64, mut mp: f64) -> (f64, f64, f64, f64, f64) {
        let zns = 1.19459e-5;
        let zes = 0.01675;
        let znl = 1.5835218e-4;
        let zel = 0.05490;
        let mut zm = self.zmos + zns * t;
        let mut zf = zm + 2.0 * zes * sin(zm);
        let mut sinzf = sin(zf);
        let mut f2 = 0.5 * sinzf * sinzf - 0.25;
        let mut f3 = -0.5 * sinzf * cos(zf);
        let ses = self.se2 * f2 + self.se3 * f3;
        let sis = self.si2 * f2 + self.si3 * f3;
        let sls = self.sl2 * f2 + self.sl3 * f3 + self.sl4 * sinzf;
        let sghs = self.sgh2 * f2 + self.sgh3 * f3 + self.sgh4 * sinzf;
        let shs = self.sh2 * f2 + self.sh3 * f3;
        zm = self.zmol + znl * t;
        zf = zm + 2.0 * zel * sin(zm);
        sinzf = sin(zf);
        f2 = 0.5 * sinzf * sinzf - 0.25;
        f3 = -0.5 * sinzf * cos(zf);
        let sel = self.ee2 * f2 + self.e3 * f3;
        let sil = self.xi2 * f2 + self.xi3 * f3;
        let sll = self.xl2 * f2 + self.xl3 * f3 + self.xl4 * sinzf;
        let sghl = self.xgh2 * f2 + self.xgh3 * f3 + self.xgh4 * sinzf;
        let shll = self.xh2 * f2 + self.xh3 * f3;
        let pe = ses + sel - self.peo;
        let pinc = sis + sil - self.pinco;
        let pl = sls + sll - self.plo;
        let mut pgh = sghs + sghl - self.pgho;
        let mut ph = shs + shll - self.pho;
        inclp += pinc;
        ep += pe;
        let sinip = sin(inclp);
        let cosip = cos(inclp);
        if inclp >= 0.2 {
            ph /= sinip;
            pgh -= cosip * ph;
            argpp += pgh;
            nodep += ph;
            mp += pl;
        } else {
            let sinop = sin(nodep);
            let cosop = cos(nodep);
            let mut alfdp = sinip * sinop;
            let mut betdp = sinip * cosop;
            let dalf = ph * cosop + pinc * cosip * sinop;
            let dbet = -ph * sinop + pinc * cosip * cosop;
            alfdp += dalf;
            betdp += dbet;
            nodep = fm(nodep);
            let xls = mp + argpp + pl + pgh + (cosip - pinc * sinip) * nodep;
            let xnoh = nodep;
            nodep = atan2(alfdp, betdp);
            if (xnoh - nodep).abs() > PI {
                if nodep < xnoh { nodep += TAU; } else { nodep -= TAU; }
            }
            mp += pl;
            argpp = xls - mp - cosip * nodep;
        }
        (ep, inclp, nodep, argpp, mp)
    }

    /// Deep-space common terms (`dscom`); stores the lunar-solar coefficients.
    #[allow(clippy::too_many_arguments)]
    fn dscom(&mut self, epoch: f64, ep: f64, argpp: f64, tc: f64, inclp: f64, nodep: f64, np: f64) -> Dscom {
        let zes = 0.01675;
        let zel = 0.05490;
        let c1ss = 2.9864797e-6;
        let c1l = 4.7968065e-7;
        let zsinis = 0.39785416;
        let zcosis = 0.91744867;
        let zcosgs = 0.1945905;
        let zsings = -0.98088458;
        let nm = np;
        let em = ep;
        let snodm = sin(nodep);
        let cnodm = cos(nodep);
        let sinomm = sin(argpp);
        let cosomm = cos(argpp);
        let sinim = sin(inclp);
        let cosim = cos(inclp);
        let emsq = em * em;
        let betasq = 1.0 - emsq;
        let rtemsq = sqrt(betasq);
        self.peo = 0.0; self.pinco = 0.0; self.plo = 0.0; self.pgho = 0.0; self.pho = 0.0;
        let day = epoch + 18261.5 + tc / 1440.0;
        let xnodce = fm(4.5236020 - 9.2422029e-4 * day);
        let stem = sin(xnodce);
        let ctem = cos(xnodce);
        let zcosil = 0.91375164 - 0.03568096 * ctem;
        let zsinil = sqrt(1.0 - zcosil * zcosil);
        let zsinhl = 0.089683511 * stem / zsinil;
        let zcoshl = sqrt(1.0 - zsinhl * zsinhl);
        let gam = 5.8351514 + 0.0019443680 * day;
        let mut zx = 0.39785416 * stem / zsinil;
        let zy = zcoshl * ctem + 0.91744867 * zsinhl * stem;
        zx = atan2(zx, zy);
        zx = gam + zx - xnodce;
        let zcosgl = cos(zx);
        let zsingl = sin(zx);
        let (mut zcosg, mut zsing, mut zcosi, mut zsini, mut zcosh, mut zsinh) = (zcosgs, zsings, zcosis, zsinis, cnodm, snodm);
        let mut cc = c1ss;
        let xnoi = 1.0 / nm;
        let mut o = Dscom { em, emsq, nm, sinim, cosim, ..Default::default() };
        let mut ss = [0.0f64; 7];
        let mut sz = [0.0f64; 9]; // sz1 sz2 sz3 sz11 sz12 sz13 sz21 sz22 sz23 (+sz31.. below)
        let mut sz3x = [0.0f64; 3];
        for lsflg in 1..=2 {
            let a1 = zcosg * zcosh + zsing * zcosi * zsinh;
            let a3 = -zsing * zcosh + zcosg * zcosi * zsinh;
            let a7 = -zcosg * zsinh + zsing * zcosi * zcosh;
            let a8 = zsing * zsini;
            let a9 = zsing * zsinh + zcosg * zcosi * zcosh;
            let a10 = zcosg * zsini;
            let a2 = cosim * a7 + sinim * a8;
            let a4 = cosim * a9 + sinim * a10;
            let a5 = -sinim * a7 + cosim * a8;
            let a6 = -sinim * a9 + cosim * a10;
            let x1 = a1 * cosomm + a2 * sinomm;
            let x2 = a3 * cosomm + a4 * sinomm;
            let x3 = -a1 * sinomm + a2 * cosomm;
            let x4 = -a3 * sinomm + a4 * cosomm;
            let x5 = a5 * sinomm;
            let x6 = a6 * sinomm;
            let x7 = a5 * cosomm;
            let x8 = a6 * cosomm;
            let z31 = 12.0 * x1 * x1 - 3.0 * x3 * x3;
            let z32 = 24.0 * x1 * x2 - 6.0 * x3 * x4;
            let z33 = 12.0 * x2 * x2 - 3.0 * x4 * x4;
            let mut z1 = 3.0 * (a1 * a1 + a2 * a2) + z31 * emsq;
            let mut z2 = 6.0 * (a1 * a3 + a2 * a4) + z32 * emsq;
            let mut z3 = 3.0 * (a3 * a3 + a4 * a4) + z33 * emsq;
            let z11 = -6.0 * a1 * a5 + emsq * (-24.0 * x1 * x7 - 6.0 * x3 * x5);
            let z12 = -6.0 * (a1 * a6 + a3 * a5) + emsq * (-24.0 * (x2 * x7 + x1 * x8) - 6.0 * (x3 * x6 + x4 * x5));
            let z13 = -6.0 * a3 * a6 + emsq * (-24.0 * x2 * x8 - 6.0 * x4 * x6);
            let z21 = 6.0 * a2 * a5 + emsq * (24.0 * x1 * x5 - 6.0 * x3 * x7);
            let z22 = 6.0 * (a4 * a5 + a2 * a6) + emsq * (24.0 * (x2 * x5 + x1 * x6) - 6.0 * (x4 * x7 + x3 * x8));
            let z23 = 6.0 * a4 * a6 + emsq * (24.0 * x2 * x6 - 6.0 * x4 * x8);
            z1 = z1 + z1 + betasq * z31;
            z2 = z2 + z2 + betasq * z32;
            z3 = z3 + z3 + betasq * z33;
            let s3 = cc * xnoi;
            let s2 = -0.5 * s3 / rtemsq;
            let s4 = s3 * rtemsq;
            let s1 = -15.0 * em * s4;
            let s5 = x1 * x3 + x2 * x4;
            let s6 = x2 * x3 + x1 * x4;
            let s7 = x2 * x4 - x1 * x3;
            o.s = [s1, s2, s3, s4, s5, s6, s7];
            o.z = [z1, z2, z3, z11, z12, z13, z21, z22, z23, z31, z32, z33];
            if lsflg == 1 {
                ss = [s1, s2, s3, s4, s5, s6, s7];
                sz = [z1, z2, z3, z11, z12, z13, z21, z22, z23];
                sz3x = [z31, z32, z33];
                zcosg = zcosgl;
                zsing = zsingl;
                zcosi = zcosil;
                zsini = zsinil;
                zcosh = zcoshl * cnodm + zsinhl * snodm;
                zsinh = snodm * zcoshl - cnodm * zsinhl;
                cc = c1l;
            }
        }
        self.zmol = fm(4.7199672 + 0.22997150 * day - gam);
        self.zmos = fm(6.2565837 + 0.017201977 * day);
        let [ss1, ss2, ss3, ss4, _ss5, ss6, ss7] = ss;
        let [sz1, sz2, sz3, sz11, sz12, sz13, sz21, sz22, sz23] = sz;
        let [sz31, sz32, sz33] = sz3x;
        let [s1, s2, s3, s4, _s5, s6, s7] = o.s;
        let [z1, z2, z3, z11, z12, z13, z21, z22, z23, z31, z32, z33] = o.z;
        self.se2 = 2.0 * ss1 * ss6;
        self.se3 = 2.0 * ss1 * ss7;
        self.si2 = 2.0 * ss2 * sz12;
        self.si3 = 2.0 * ss2 * (sz13 - sz11);
        self.sl2 = -2.0 * ss3 * sz2;
        self.sl3 = -2.0 * ss3 * (sz3 - sz1);
        self.sl4 = -2.0 * ss3 * (-21.0 - 9.0 * emsq) * zes;
        self.sgh2 = 2.0 * ss4 * sz32;
        self.sgh3 = 2.0 * ss4 * (sz33 - sz31);
        self.sgh4 = -18.0 * ss4 * zes;
        self.sh2 = -2.0 * ss2 * sz22;
        self.sh3 = -2.0 * ss2 * (sz23 - sz21);
        self.ee2 = 2.0 * s1 * s6;
        self.e3 = 2.0 * s1 * s7;
        self.xi2 = 2.0 * s2 * z12;
        self.xi3 = 2.0 * s2 * (z13 - z11);
        self.xl2 = -2.0 * s3 * z2;
        self.xl3 = -2.0 * s3 * (z3 - z1);
        self.xl4 = -2.0 * s3 * (-21.0 - 9.0 * emsq) * zel;
        self.xgh2 = 2.0 * s4 * z32;
        self.xgh3 = 2.0 * s4 * (z33 - z31);
        self.xgh4 = -18.0 * s4 * zel;
        self.xh2 = -2.0 * s2 * z22;
        self.xh3 = -2.0 * s2 * (z23 - z21);
        o.ss = ss;
        o.sz = [sz1, sz2, sz3, sz11, sz12, sz13, sz21, sz22, sz23, sz31, sz32, sz33];
        o
    }

    /// Deep-space initialisation (`dsinit`): secular rates and resonance terms.
    #[allow(clippy::too_many_arguments)]
    fn dsinit(&mut self, xke: f64, c: &Dscom, tc: f64, mo: f64, mdot: f64, no: f64, nodeo: f64, nodedot: f64, xpidot: f64,
        ecco: f64, eccsq: f64, em_in: f64, _argpm: f64, inclm: f64, _mm: f64, nm: f64, _nodem: f64) {
        let q22 = 1.7891679e-6;
        let q31 = 2.1460748e-6;
        let q33 = 2.2123015e-7;
        let root22 = 1.7891679e-6;
        let root44 = 7.3636953e-9;
        let root54 = 2.1765803e-9;
        let rptim = RPTIM;
        let root32 = 3.7393792e-7;
        let root52 = 1.1428639e-7;
        let znl = 1.5835218e-4;
        let zns = 1.19459e-5;
        let (cosim, sinim, emsq) = (c.cosim, c.sinim, c.emsq);
        let [s1, s2, s3, s4, s5, _, _] = c.s;
        let [ss1, ss2, ss3, ss4, ss5, _, _] = c.ss;
        let [sz1, _sz2, sz3, sz11, _sz12, sz13, sz21, _sz22, sz23, sz31, _sz32, sz33] = c.sz;
        let [z1, _z2, z3, z11, _z12, z13, z21, _z22, z23, z31, _z32, z33] = c.z;
        let mut em = em_in;
        self.irez = 0;
        if 0.0034906585 < nm && nm < 0.0052359877 { self.irez = 1; }
        if (8.26e-3..=9.24e-3).contains(&nm) && em >= 0.5 { self.irez = 2; }
        let ses = ss1 * zns * ss5;
        let sis = ss2 * zns * (sz11 + sz13);
        let sls = -zns * ss3 * (sz1 + sz3 - 14.0 - 6.0 * emsq);
        let sghs = ss4 * zns * (sz31 + sz33 - 6.0);
        let mut shs = -zns * ss2 * (sz21 + sz23);
        if !(5.2359877e-2..=PI - 5.2359877e-2).contains(&inclm) { shs = 0.0; }
        if sinim != 0.0 { shs /= sinim; }
        let sgs = sghs - cosim * shs;
        self.dedt = ses + s1 * znl * s5;
        self.didt = sis + s2 * znl * (z11 + z13);
        self.dmdt = sls - znl * s3 * (z1 + z3 - 14.0 - 6.0 * emsq);
        let sghl = s4 * znl * (z31 + z33 - 6.0);
        let mut shll = -znl * s2 * (z21 + z23);
        if !(5.2359877e-2..=PI - 5.2359877e-2).contains(&inclm) { shll = 0.0; }
        self.domdt = sgs + sghl;
        self.dnodt = shs;
        if sinim != 0.0 {
            self.domdt -= cosim / sinim * shll;
            self.dnodt += shll / sinim;
        }
        let theta = fm(self.gsto + tc * rptim);
        // em, inclm, argpm, nodem, mm += rates * t with t = 0 at initialisation: unchanged.
        if self.irez != 0 {
            let aonv = pow(nm / xke, X2O3);
            if self.irez == 2 {
                let cosisq = cosim * cosim;
                let emo = em;
                em = ecco;
                let emsq2 = eccsq;
                let eoc = em * emsq2;
                let g201 = -0.306 - (em - 0.64) * 0.440;
                let (g211, g310, g322, g410, g422, g520);
                if em <= 0.65 {
                    g211 = 3.616 - 13.2470 * em + 16.2900 * emsq2;
                    g310 = -19.302 + 117.3900 * em - 228.4190 * emsq2 + 156.5910 * eoc;
                    g322 = -18.9068 + 109.7927 * em - 214.6334 * emsq2 + 146.5816 * eoc;
                    g410 = -41.122 + 242.6940 * em - 471.0940 * emsq2 + 313.9530 * eoc;
                    g422 = -146.407 + 841.8800 * em - 1629.014 * emsq2 + 1083.4350 * eoc;
                    g520 = -532.114 + 3017.977 * em - 5740.032 * emsq2 + 3708.2760 * eoc;
                } else {
                    g211 = -72.099 + 331.819 * em - 508.738 * emsq2 + 266.724 * eoc;
                    g310 = -346.844 + 1582.851 * em - 2415.925 * emsq2 + 1246.113 * eoc;
                    g322 = -342.585 + 1554.908 * em - 2366.899 * emsq2 + 1215.972 * eoc;
                    g410 = -1052.797 + 4758.686 * em - 7193.992 * emsq2 + 3651.957 * eoc;
                    g422 = -3581.690 + 16178.110 * em - 24462.770 * emsq2 + 12422.520 * eoc;
                    g520 = if em > 0.715 { -5149.66 + 29936.92 * em - 54087.36 * emsq2 + 31324.56 * eoc } else { 1464.74 - 4664.75 * em + 3763.64 * emsq2 };
                }
                let (g533, g521, g532);
                if em < 0.7 {
                    g533 = -919.22770 + 4988.6100 * em - 9064.7700 * emsq2 + 5542.21 * eoc;
                    g521 = -822.71072 + 4568.6173 * em - 8491.4146 * emsq2 + 5337.524 * eoc;
                    g532 = -853.66600 + 4690.2500 * em - 8624.7700 * emsq2 + 5341.4 * eoc;
                } else {
                    g533 = -37995.780 + 161616.52 * em - 229838.20 * emsq2 + 109377.94 * eoc;
                    g521 = -51752.104 + 218913.95 * em - 309468.16 * emsq2 + 146349.42 * eoc;
                    g532 = -40023.880 + 170470.89 * em - 242699.48 * emsq2 + 115605.82 * eoc;
                }
                let sini2 = sinim * sinim;
                let f220 = 0.75 * (1.0 + 2.0 * cosim + cosisq);
                let f221 = 1.5 * sini2;
                let f321 = 1.875 * sinim * (1.0 - 2.0 * cosim - 3.0 * cosisq);
                let f322 = -1.875 * sinim * (1.0 + 2.0 * cosim - 3.0 * cosisq);
                let f441 = 35.0 * sini2 * f220;
                let f442 = 39.3750 * sini2 * sini2;
                let f522 = 9.84375 * sinim * (sini2 * (1.0 - 2.0 * cosim - 5.0 * cosisq) + 0.33333333 * (-2.0 + 4.0 * cosim + 6.0 * cosisq));
                let f523 = sinim * (4.92187512 * sini2 * (-2.0 - 4.0 * cosim + 10.0 * cosisq) + 6.56250012 * (1.0 + 2.0 * cosim - 3.0 * cosisq));
                let f542 = 29.53125 * sinim * (2.0 - 8.0 * cosim + cosisq * (-12.0 + 8.0 * cosim + 10.0 * cosisq));
                let f543 = 29.53125 * sinim * (-2.0 - 8.0 * cosim + cosisq * (12.0 + 8.0 * cosim - 10.0 * cosisq));
                let xno2 = nm * nm;
                let ainv2 = aonv * aonv;
                let mut temp1 = 3.0 * xno2 * ainv2;
                let mut temp = temp1 * root22;
                self.d2201 = temp * f220 * g201;
                self.d2211 = temp * f221 * g211;
                temp1 *= aonv;
                temp = temp1 * root32;
                self.d3210 = temp * f321 * g310;
                self.d3222 = temp * f322 * g322;
                temp1 *= aonv;
                temp = 2.0 * temp1 * root44;
                self.d4410 = temp * f441 * g410;
                self.d4422 = temp * f442 * g422;
                temp1 *= aonv;
                temp = temp1 * root52;
                self.d5220 = temp * f522 * g520;
                self.d5232 = temp * f523 * g532;
                temp = 2.0 * temp1 * root54;
                self.d5421 = temp * f542 * g521;
                self.d5433 = temp * f543 * g533;
                self.xlamo = fm(mo + nodeo + nodeo - theta - theta);
                self.xfact = mdot + self.dmdt + 2.0 * (nodedot + self.dnodt - rptim) - no;
                let _ = emo;
            }
            if self.irez == 1 {
                let g200 = 1.0 + emsq * (-2.5 + 0.8125 * emsq);
                let g310 = 1.0 + 2.0 * emsq;
                let g300 = 1.0 + emsq * (-6.0 + 6.60937 * emsq);
                let f220 = 0.75 * (1.0 + cosim) * (1.0 + cosim);
                let f311 = 0.9375 * sinim * sinim * (1.0 + 3.0 * cosim) - 0.75 * (1.0 + cosim);
                let mut f330 = 1.0 + cosim;
                f330 = 1.875 * f330 * f330 * f330;
                self.del1 = 3.0 * nm * nm * aonv * aonv;
                self.del2 = 2.0 * self.del1 * f220 * g200 * q22;
                self.del3 = 3.0 * self.del1 * f330 * g300 * q33 * aonv;
                self.del1 = self.del1 * f311 * g310 * q31 * aonv;
                self.xlamo = fm(mo + nodeo + self.argpo - theta);
                self.xfact = mdot + xpidot - rptim + self.dmdt + self.domdt + self.dnodt - no;
            }
        }
    }

    /// Deep-space secular effects and resonance integration (`dspace`), from the epoch.
    #[allow(clippy::too_many_arguments)]
    fn dspace(&self, t: f64, em: f64, argpm: f64, inclm: f64, mm: f64, nodem: f64, nm_in: f64) -> (f64, f64, f64, f64, f64, f64) {
        let fasx2 = 0.13130908;
        let fasx4 = 2.8843198;
        let fasx6 = 0.37448087;
        let g22 = 5.7686396;
        let g32 = 0.95240898;
        let g44 = 1.8014998;
        let g52 = 1.0508330;
        let g54 = 4.4108898;
        let rptim = RPTIM;
        let stepp = 720.0;
        let stepn = -720.0;
        let step2 = 259200.0;
        let tc = t;
        let theta = fm(self.gsto + tc * rptim);
        let em = em + self.dedt * t;
        let inclm = inclm + self.didt * t;
        let argpm = argpm + self.domdt * t;
        let nodem = nodem + self.dnodt * t;
        let mut mm = mm + self.dmdt * t;
        let mut nm = nm_in;
        if self.irez != 0 {
            let no = self.no_unkozai;
            let mut atime = 0.0;
            let mut xni = no;
            let mut xli = self.xlamo;
            let delt = if t > 0.0 { stepp } else { stepn };
            let (mut xndt, mut xldot, mut xnddt);
            let ft;
            loop {
                if self.irez != 2 {
                    xndt = self.del1 * sin(xli - fasx2) + self.del2 * sin(2.0 * (xli - fasx4)) + self.del3 * sin(3.0 * (xli - fasx6));
                    xldot = xni + self.xfact;
                    xnddt = self.del1 * cos(xli - fasx2) + 2.0 * self.del2 * cos(2.0 * (xli - fasx4)) + 3.0 * self.del3 * cos(3.0 * (xli - fasx6));
                    xnddt *= xldot;
                } else {
                    let xomi = self.argpo + self.argpdot * atime;
                    let x2omi = xomi + xomi;
                    let x2li = xli + xli;
                    xndt = self.d2201 * sin(x2omi + xli - g22) + self.d2211 * sin(xli - g22)
                        + self.d3210 * sin(xomi + xli - g32) + self.d3222 * sin(-xomi + xli - g32)
                        + self.d4410 * sin(x2omi + x2li - g44) + self.d4422 * sin(x2li - g44)
                        + self.d5220 * sin(xomi + xli - g52) + self.d5232 * sin(-xomi + xli - g52)
                        + self.d5421 * sin(xomi + x2li - g54) + self.d5433 * sin(-xomi + x2li - g54);
                    xldot = xni + self.xfact;
                    xnddt = self.d2201 * cos(x2omi + xli - g22) + self.d2211 * cos(xli - g22)
                        + self.d3210 * cos(xomi + xli - g32) + self.d3222 * cos(-xomi + xli - g32)
                        + self.d5220 * cos(xomi + xli - g52) + self.d5232 * cos(-xomi + xli - g52)
                        + 2.0 * (self.d4410 * cos(x2omi + x2li - g44) + self.d4422 * cos(x2li - g44)
                        + self.d5421 * cos(xomi + x2li - g54) + self.d5433 * cos(-xomi + x2li - g54));
                    xnddt *= xldot;
                }
                if (t - atime).abs() >= stepp {
                    xli = xli + xldot * delt + xndt * step2;
                    xni = xni + xndt * delt + xnddt * step2;
                    atime += delt;
                } else {
                    ft = t - atime;
                    break;
                }
            }
            nm = xni + xndt * ft + xnddt * ft * ft * 0.5;
            let xl = xli + xldot * ft + xndt * ft * ft * 0.5;
            if self.irez != 1 {
                mm = xl - 2.0 * nodem + 2.0 * theta;
            } else {
                mm = xl - nodem - argpm + theta;
            }
            let dndt = nm - no;
            nm = no + dndt;
        }
        (em, argpm, inclm, mm, nodem, nm)
    }
}

/// Intermediate results of `dscom` needed by `dsinit`.
#[derive(Default)]
struct Dscom {
    em: f64,
    emsq: f64,
    nm: f64,
    sinim: f64,
    cosim: f64,
    s: [f64; 7],
    ss: [f64; 7],
    z: [f64; 12],
    sz: [f64; 12],
}

/// TLE epoch (year, fractional day of year) → Julian date split, as Vallado's `days2mdhms` +
/// `jday` (seconds rounded to the microsecond).
fn epoch_from_days(year: i32, days: f64) -> (f64, f64) {
    let mut second = days * 86400.0;
    second = (second * 1e6).round() / 1e6;
    let minute_total = (second / 60.0).floor();
    let mut sec = second - minute_total * 60.0;
    sec = (sec * 1e6).round() / 1e6;
    let minute_total = minute_total as i64;
    let minute = (minute_total % 60) as u32;
    let hour_total = minute_total / 60;
    let hour = (hour_total % 24) as u32;
    let day_of_year = hour_total / 24;
    let leap = (year % 400 == 0 || (year % 4 == 0 && year % 100 != 0)) as i64;
    let feb = (2 - leap) * ((day_of_year >= 60 + leap) as i64);
    let aug = (day_of_year >= 215) as i64;
    let v = 2 * (day_of_year - 1 + 30 * aug + feb);
    let mut month = v.div_euclid(61) + 1 - aug;
    let mut day = v.rem_euclid(61) / 2 + 1;
    if month == 13 { month = 12; day += 31; }
    jday(year, month as u32, day as u32, hour, minute, sec)
}

/// TEME position (km) → Earth-fixed (km), rotating by Greenwich mean sidereal time (polar motion
/// neglected).
pub fn teme_to_ecef(r: [f64; 3], jd_ut1: f64) -> [f64; 3] {
    let g = gstime(jd_ut1);
    let (s, c) = (sin(g), cos(g));
    [c * r[0] + s * r[1], -s * r[0] + c * r[1], r[2]]
}

#[cfg(test)]
mod tests {
    use super::*;

    const VER_TLE: &str = include_str!("../tests/data/SGP4-VER.TLE");
    const VER_OUT: &str = include_str!("../tests/data/tcppver.out");

    /// Vallado's verification set (`SGP4-VER.TLE` / `tcppver.out`, as shipped with python-sgp4):
    /// every published position within 1 m (acceptance criterion of P11.2), and the same seven
    /// failure cases (codes 1, 1, 6, 6, 4, 3, 6).
    #[test]
    fn vallado_verification_set() {
        let mut expected: Vec<(u32, Vec<[f64; 4]>)> = Vec::new();
        for line in VER_OUT.lines() {
            let f: Vec<&str> = line.split_whitespace().collect();
            if f.len() == 2 && f[1] == "xx" {
                expected.push((f[0].parse().unwrap(), Vec::new()));
            } else if f.len() >= 4 {
                let v: Vec<f64> = f[..4].iter().map(|x| x.parse().unwrap()).collect();
                expected.last_mut().unwrap().1.push([v[0], v[1], v[2], v[3]]);
            }
        }
        let mut lines = VER_TLE.lines().filter(|l| !l.starts_with('#'));
        let mut worst: f64 = 0.0;
        let mut n = 0;
        let mut codes = Vec::new();
        let mut k = 0;
        while let Some(l1) = lines.next() {
            if !l1.starts_with('1') { continue; }
            let l2 = lines.next().unwrap();
            let sat = Satrec::from_tle(l1, &l2[..69.min(l2.len())]).unwrap();
            let (num, rows) = &expected[k];
            k += 1;
            assert_eq!(*num, sat.satnum);
            // Times as the reference generator steps them.
            let tail: Vec<f64> = l2[69..].split_whitespace().map(|x| x.parse().unwrap()).collect();
            let (t0, t1, dt) = (tail[0], tail[1], tail[2]);
            let mut times = vec![0.0];
            let mut ts = t0;
            while ts <= t1 {
                if !(ts == t0 && t0 == 0.0) { times.push(ts); }
                ts += dt;
            }
            if ts - t1 < dt - 1e-6 { times.push(t1); }
            for (i, &tm) in times.iter().enumerate() {
                match sat.propagate(tm) {
                    Ok((r, _)) => {
                        let row = rows[i];
                        assert!((row[0] - tm).abs() < 1e-6, "satellite {} time {} vs {}", sat.satnum, tm, row[0]);
                        let d = sqrt((r[0] - row[1]) * (r[0] - row[1]) + (r[1] - row[2]) * (r[1] - row[2]) + (r[2] - row[3]) * (r[2] - row[3]));
                        worst = worst.max(d);
                        n += 1;
                        assert!(d < 1e-3, "satellite {} at {} min: {} km off", sat.satnum, tm, d);
                    }
                    Err(e) => {
                        assert!(i == 0 || i == rows.len(), "satellite {} failed at {} min, reference went on", sat.satnum, tm);
                        codes.push(e as i32);
                        break;
                    }
                }
            }
        }
        assert_eq!(k, expected.len());
        assert_eq!(codes, vec![1, 1, 6, 6, 4, 3, 6]);
        assert!(n > 600, "{n} points");
        eprintln!("SGP4 verification: {n} points, worst {:.3} mm", worst * 1e6);
    }

    #[test]
    fn gst_and_jday() {
        let (jd, fr) = jday(2000, 1, 1, 12, 0, 0.0);
        assert_eq!(jd + fr, 2451545.0);
        // GMST at J2000.0: 280.46061837°.
        assert!((gstime(2451545.0) / DEG2RAD - 280.46061837).abs() < 1e-6);
    }
}
