//! Raw bindings to the Swiss Ephemeris C library, version 2.10.03 (vendored in `vendor/swisseph`).
//!
//! Only the functions that the engine needs are declared. All of them are `unsafe`.
//! ⚠️ The library has one global state (built with `TLSOFF`). Call it from one thread at a time.
//! The safe wrapper is in the engine crate.
//!
//! Licence of the C source: `vendor/swisseph/LICENSE` (AGPL-3.0 option).

#![allow(non_upper_case_globals)]

use std::os::raw::{c_char, c_double, c_int};

/// Length of the error text buffer (`serr`) that the library writes into.
pub const AS_MAXCH: usize = 256;

pub const SE_GREG_CAL: c_int = 1;
pub const SE_JUL_CAL: c_int = 0;

pub const SE_SUN: c_int = 0;
pub const SE_MOON: c_int = 1;
pub const SE_MERCURY: c_int = 2;
pub const SE_VENUS: c_int = 3;
pub const SE_MARS: c_int = 4;
pub const SE_JUPITER: c_int = 5;
pub const SE_SATURN: c_int = 6;
pub const SE_URANUS: c_int = 7;
pub const SE_NEPTUNE: c_int = 8;
pub const SE_PLUTO: c_int = 9;
pub const SE_MEAN_NODE: c_int = 10;
pub const SE_TRUE_NODE: c_int = 11;
pub const SE_ECL_NUT: c_int = -1;

pub const SEFLG_JPLEPH: c_int = 1;
pub const SEFLG_SWIEPH: c_int = 2;
pub const SEFLG_MOSEPH: c_int = 4;
pub const SEFLG_HELCTR: c_int = 8;
pub const SEFLG_TRUEPOS: c_int = 16;
pub const SEFLG_J2000: c_int = 32;
pub const SEFLG_NONUT: c_int = 64;
pub const SEFLG_SPEED: c_int = 256;
pub const SEFLG_NOGDEFL: c_int = 512;
pub const SEFLG_NOABERR: c_int = 1024;
pub const SEFLG_EQUATORIAL: c_int = 2048;
pub const SEFLG_XYZ: c_int = 4096;
pub const SEFLG_RADIANS: c_int = 8192;
pub const SEFLG_BARYCTR: c_int = 16384;
pub const SEFLG_TOPOCTR: c_int = 32 * 1024;
pub const SEFLG_SIDEREAL: c_int = 64 * 1024;

pub const SE_SIDM_FAGAN_BRADLEY: c_int = 0;
pub const SE_SIDM_LAHIRI: c_int = 1;
pub const SE_SIDM_TRUE_CITRA: c_int = 27;
pub const SE_SIDM_LAHIRI_1940: c_int = 43;
pub const SE_SIDM_LAHIRI_VP285: c_int = 44;
pub const SE_SIDM_LAHIRI_ICRC: c_int = 46;
pub const SE_SIDM_USER: c_int = 255;

pub const SE_SIDBIT_ECL_T0: c_int = 256;
pub const SE_SIDBIT_SSY_PLANE: c_int = 512;
pub const SE_SIDBIT_USER_UT: c_int = 1024;
pub const SE_SIDBIT_ECL_DATE: c_int = 2048;
pub const SE_SIDBIT_NO_PREC_OFFSET: c_int = 4096;
pub const SE_SIDBIT_PREC_ORIG: c_int = 8192;

pub const SE_CALC_RISE: c_int = 1;
pub const SE_CALC_SET: c_int = 2;
pub const SE_CALC_MTRANSIT: c_int = 4;
pub const SE_CALC_ITRANSIT: c_int = 8;
pub const SE_BIT_DISC_CENTER: c_int = 256;
pub const SE_BIT_DISC_BOTTOM: c_int = 8192;
pub const SE_BIT_GEOCTR_NO_ECL_LAT: c_int = 128;
pub const SE_BIT_NO_REFRACTION: c_int = 512;
pub const SE_BIT_FIXED_DISC_SIZE: c_int = 16384;
/// Uses the older, slower rise/set method (the one of Swiss Ephemeris 2.02).
pub const SE_BIT_FORCE_SLOW_METHOD: c_int = 32768;
pub const SE_BIT_HINDU_RISING: c_int = SE_BIT_DISC_CENTER | SE_BIT_NO_REFRACTION | SE_BIT_GEOCTR_NO_ECL_LAT;

pub const ERR: c_int = -1;
pub const SE_DELTAT_AUTOMATIC: c_double = -1e-10;

unsafe extern "C" {
    pub fn swe_version(buffer: *mut c_char) -> *mut c_char;
    pub fn swe_set_ephe_path(path: *const c_char);
    pub fn swe_close();
    pub fn swe_set_sid_mode(sid_mode: c_int, t0: c_double, ayan_t0: c_double);
    pub fn swe_set_topo(geolon: c_double, geolat: c_double, geoalt: c_double);
    /// `samod` = a version name such as `"SE2.02.01"` (models of that version), or a list of model numbers.
    pub fn swe_set_astro_models(samod: *mut c_char, iflag: c_int);
    pub fn swe_set_tid_acc(t_acc: c_double);
    /// A fixed ΔT (days) for all calls that follow. `SE_DELTAT_AUTOMATIC` = the library's own ΔT again.
    pub fn swe_set_delta_t_userdef(dt: c_double);
    pub fn swe_get_tid_acc() -> c_double;

    pub fn swe_julday(year: c_int, month: c_int, day: c_int, hour: c_double, gregflag: c_int) -> c_double;
    pub fn swe_revjul(jd: c_double, gregflag: c_int, year: *mut c_int, month: *mut c_int, day: *mut c_int, hour: *mut c_double);
    pub fn swe_deltat_ex(tjd: c_double, iflag: c_int, serr: *mut c_char) -> c_double;

    pub fn swe_calc_ut(tjd_ut: c_double, ipl: c_int, iflag: c_int, xx: *mut c_double, serr: *mut c_char) -> c_int;
    pub fn swe_calc(tjd_et: c_double, ipl: c_int, iflag: c_int, xx: *mut c_double, serr: *mut c_char) -> c_int;
    pub fn swe_fixstar2_ut(star: *mut c_char, tjd_ut: c_double, iflag: c_int, xx: *mut c_double, serr: *mut c_char) -> c_int;
    pub fn swe_fixstar2(star: *mut c_char, tjd_et: c_double, iflag: c_int, xx: *mut c_double, serr: *mut c_char) -> c_int;

    pub fn swe_get_ayanamsa_ex_ut(tjd_ut: c_double, iflag: c_int, daya: *mut c_double, serr: *mut c_char) -> c_int;
    pub fn swe_get_ayanamsa_ex(tjd_et: c_double, iflag: c_int, daya: *mut c_double, serr: *mut c_char) -> c_int;

    pub fn swe_houses_ex(tjd_ut: c_double, iflag: c_int, geolat: c_double, geolon: c_double, hsys: c_int, cusps: *mut c_double, ascmc: *mut c_double) -> c_int;
    pub fn swe_houses_armc(armc: c_double, geolat: c_double, eps: c_double, hsys: c_int, cusps: *mut c_double, ascmc: *mut c_double) -> c_int;
    pub fn swe_sidtime(tjd_ut: c_double) -> c_double;
    /// Equation of time (apparent minus mean solar time) in days.
    pub fn swe_time_equ(tjd_ut: c_double, te: *mut c_double, serr: *mut c_char) -> c_int;
    pub fn swe_sidtime0(tjd_ut: c_double, eps: c_double, nut: c_double) -> c_double;

    pub fn swe_rise_trans(
        tjd_ut: c_double,
        ipl: c_int,
        starname: *mut c_char,
        epheflag: c_int,
        rsmi: c_int,
        geopos: *mut c_double,
        atpress: c_double,
        attemp: c_double,
        tret: *mut c_double,
        serr: *mut c_char,
    ) -> c_int;
    pub fn swe_rise_trans_true_hor(
        tjd_ut: c_double,
        ipl: c_int,
        starname: *mut c_char,
        epheflag: c_int,
        rsmi: c_int,
        geopos: *mut c_double,
        atpress: c_double,
        attemp: c_double,
        horhgt: c_double,
        tret: *mut c_double,
        serr: *mut c_char,
    ) -> c_int;
}
