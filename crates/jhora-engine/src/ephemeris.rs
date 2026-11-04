//! A safe wrapper around the Swiss Ephemeris C library.
//!
//! ⚠️ The library has one global state. Every call goes through one lock ([`Ephemeris::lock`]).
//! ⚠️ Without its data files (`.se1`), the library silently uses a less accurate model (Moshier).
//! This wrapper refuses such a result. Why: JHora always uses the data files, so a Moshier value
//! is a wrong number that looks right.

use std::ffi::CString;
use std::os::raw::{c_char, c_int};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use swisseph_sys as swe;

use crate::EngineError;
use crate::delta_t::jhora_delta_t_days;

/// What the library is set to now: (data folder, compatibility).
static LIBRARY: Mutex<Option<(PathBuf, Compatibility)>> = Mutex::new(None);

/// Which astronomical models the library uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Compatibility {
    /// The models of Swiss Ephemeris 2.02.01, which JHora 8.0 ships, and JHora's ΔT ([`crate::delta_t`]).
    /// The default. Why: the numbers must match JHora (`AGENTS.md` §2).
    Jhora8,
    /// The models of the vendored library (2.10.03).
    Current,
}

/// The Swiss Ephemeris with its data folder.
#[derive(Debug, Clone)]
pub struct Ephemeris {
    path: PathBuf,
    compatibility: Compatibility,
}

impl Ephemeris {
    /// `path` is the folder with the `.se1` files (for example `sepl_18.se1` and `semo_18.se1`).
    pub fn new(path: impl Into<PathBuf>) -> Result<Self, EngineError> {
        let path = path.into();
        if !path.join("sepl_18.se1").is_file() || !path.join("semo_18.se1").is_file() {
            return Err(EngineError::Ephemeris(format!(
                "the folder \"{}\" does not have the Swiss Ephemeris data files (sepl_18.se1, semo_18.se1)",
                path.display()
            )));
        }
        Ok(Self { path, compatibility: Compatibility::Jhora8 })
    }

    pub fn with_compatibility(mut self, compatibility: Compatibility) -> Self {
        self.compatibility = compatibility;
        self
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Takes the library for this thread. Other threads wait.
    pub fn lock(&self) -> Result<Swe<'_>, EngineError> {
        let mut guard = LIBRARY.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let wanted = (self.path.clone(), self.compatibility);
        if guard.as_ref() != Some(&wanted) {
            let text = CString::new(self.path.to_string_lossy().as_bytes())
                .map_err(|_| EngineError::Ephemeris("the ephemeris path has a NUL character".into()))?;
            // An empty text selects the models of this library version.
            let models = match self.compatibility {
                Compatibility::Jhora8 => c"SE2.02.01",
                Compatibility::Current => c"",
            };
            // SAFETY: the strings are valid and NUL-terminated; the lock is held.
            unsafe {
                swe::swe_close();
                swe::swe_set_ephe_path(text.as_ptr());
                swe::swe_set_astro_models(models.as_ptr() as *mut c_char, swe::SEFLG_SWIEPH);
                swe::swe_set_delta_t_userdef(swe::SE_DELTAT_AUTOMATIC);
            }
            *guard = Some(wanted);
        }
        let compatibility = self.compatibility;
        Ok(Swe { _guard: guard, compatibility })
    }
}

/// The locked library. All calls are methods of this type, so no call can run without the lock.
pub struct Swe<'a> {
    _guard: MutexGuard<'a, Option<(PathBuf, Compatibility)>>,
    compatibility: Compatibility,
}

/// A body position: longitude, latitude, distance and their daily speeds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Position {
    pub longitude: f64,
    pub latitude: f64,
    pub distance: f64,
    pub longitude_speed: f64,
    pub latitude_speed: f64,
    pub distance_speed: f64,
}

fn error_text(buffer: &[c_char]) -> String {
    let bytes: Vec<u8> = buffer.iter().take_while(|&&c| c != 0).map(|&c| c as u8).collect();
    String::from_utf8_lossy(&bytes).into_owned()
}

impl Swe<'_> {
    /// In JHora mode, gives the library JHora's ΔT for this moment. Call it before every call with a UT time.
    /// Why: the library's own ΔT (2.10.03) differs from JHora's, so the Moon would move by up to minutes of arc.
    fn use_time(&self, jd_ut: f64) {
        if self.compatibility == Compatibility::Jhora8 {
            // SAFETY: plain value; the lock is held.
            unsafe { swe::swe_set_delta_t_userdef(jhora_delta_t_days(jd_ut)) };
        }
    }

    pub fn version(&self) -> String {
        let mut buffer = [0 as c_char; swe::AS_MAXCH];
        // SAFETY: the buffer has the size that the library expects.
        unsafe { swe::swe_version(buffer.as_mut_ptr()) };
        error_text(&buffer)
    }

    /// Julian day number (UT or ET, as given) of a calendar date and time.
    pub fn julday(&self, year: i32, month: u32, day: u32, hours: f64, gregorian: bool) -> f64 {
        let calendar = if gregorian { swe::SE_GREG_CAL } else { swe::SE_JUL_CAL };
        // SAFETY: plain values.
        unsafe { swe::swe_julday(year, month as c_int, day as c_int, hours, calendar) }
    }

    /// The calendar date of a Julian day number: year, month, day, hours.
    pub fn revjul(&self, jd: f64, gregorian: bool) -> (i32, u32, u32, f64) {
        let calendar = if gregorian { swe::SE_GREG_CAL } else { swe::SE_JUL_CAL };
        let (mut year, mut month, mut day, mut hours) = (0, 0, 0, 0.0);
        // SAFETY: the out pointers are valid.
        unsafe { swe::swe_revjul(jd, calendar, &mut year, &mut month, &mut day, &mut hours) };
        (year, month as u32, day as u32, hours)
    }

    /// Delta T (ET − UT) in days.
    pub fn delta_t(&self, jd_ut: f64) -> f64 {
        self.use_time(jd_ut);
        let mut buffer = [0 as c_char; swe::AS_MAXCH];
        // SAFETY: the buffer has the size that the library expects.
        unsafe { swe::swe_deltat_ex(jd_ut, swe::SEFLG_SWIEPH, buffer.as_mut_ptr()) }
    }

    /// The position of a body at a UT Julian day. `flags` must contain `SEFLG_SWIEPH`.
    pub fn calc_ut(&self, jd_ut: f64, body: i32, flags: i32) -> Result<Position, EngineError> {
        self.use_time(jd_ut);
        let mut values = [0.0f64; 6];
        let mut buffer = [0 as c_char; swe::AS_MAXCH];
        // SAFETY: the arrays have the sizes that the library expects.
        let returned = unsafe { swe::swe_calc_ut(jd_ut, body, flags, values.as_mut_ptr(), buffer.as_mut_ptr()) };
        check_returned(returned, flags, &buffer)?;
        Ok(Position {
            longitude: values[0],
            latitude: values[1],
            distance: values[2],
            longitude_speed: values[3],
            latitude_speed: values[4],
            distance_speed: values[5],
        })
    }

    /// Obliquity and nutation at a UT Julian day: (true obliquity, mean obliquity, nutation in longitude, nutation in obliquity).
    pub fn obliquity_nutation(&self, jd_ut: f64) -> Result<(f64, f64, f64, f64), EngineError> {
        let position = self.calc_ut(jd_ut, swe::SE_ECL_NUT, swe::SEFLG_SWIEPH)?;
        Ok((position.longitude, position.latitude, position.distance, position.longitude_speed))
    }

    /// The position of a fixed star (for example `"Spica"`) at a UT Julian day.
    pub fn fixed_star_ut(&self, name: &str, jd_ut: f64, flags: i32) -> Result<Position, EngineError> {
        self.use_time(jd_ut);
        self.fixed_star_call(name, jd_ut, flags, true)
    }

    /// The position of a fixed star at a TT (ephemeris time) Julian day.
    pub fn fixed_star_tt(&self, name: &str, jd_tt: f64, flags: i32) -> Result<Position, EngineError> {
        self.fixed_star_call(name, jd_tt, flags, false)
    }

    fn fixed_star_call(&self, name: &str, jd: f64, flags: i32, is_ut: bool) -> Result<Position, EngineError> {
        let mut star = [0 as c_char; swe::AS_MAXCH];
        for (slot, byte) in star.iter_mut().zip(name.bytes().take(swe::AS_MAXCH - 1)) {
            *slot = byte as c_char;
        }
        let mut values = [0.0f64; 6];
        let mut buffer = [0 as c_char; swe::AS_MAXCH];
        // SAFETY: the arrays have the sizes that the library expects; the star name is NUL-terminated.
        let returned = unsafe {
            if is_ut {
                swe::swe_fixstar2_ut(star.as_mut_ptr(), jd, flags, values.as_mut_ptr(), buffer.as_mut_ptr())
            } else {
                swe::swe_fixstar2(star.as_mut_ptr(), jd, flags, values.as_mut_ptr(), buffer.as_mut_ptr())
            }
        };
        check_returned(returned, flags, &buffer)?;
        Ok(Position {
            longitude: values[0],
            latitude: values[1],
            distance: values[2],
            longitude_speed: values[3],
            latitude_speed: values[4],
            distance_speed: values[5],
        })
    }

    pub fn set_sidereal_mode(&self, mode: i32, t0: f64, ayanamsa_t0: f64) {
        // SAFETY: plain values.
        unsafe { swe::swe_set_sid_mode(mode, t0, ayanamsa_t0) };
    }

    /// The ayanamsa of the current sidereal mode at a UT Julian day.
    pub fn ayanamsa_ut(&self, jd_ut: f64, flags: i32) -> Result<f64, EngineError> {
        self.use_time(jd_ut);
        let mut value = 0.0;
        let mut buffer = [0 as c_char; swe::AS_MAXCH];
        // SAFETY: the out pointer and the buffer are valid.
        let returned = unsafe { swe::swe_get_ayanamsa_ex_ut(jd_ut, flags, &mut value, buffer.as_mut_ptr()) };
        check_returned(returned, flags, &buffer)?;
        Ok(value)
    }

    /// House cusps and angles. Returns (cusps 1–12, [ascendant, MC, ARMC, vertex, …]).
    pub fn houses(&self, jd_ut: f64, flags: i32, latitude: f64, longitude: f64, system: u8) -> ([f64; 12], [f64; 10]) {
        self.use_time(jd_ut);
        let mut cusps = [0.0f64; 13];
        let mut angles = [0.0f64; 10];
        // SAFETY: the arrays have the sizes that the library expects (13 cusps for normal systems, 10 angles).
        unsafe {
            swe::swe_houses_ex(jd_ut, flags, latitude, longitude, c_int::from(system), cusps.as_mut_ptr(), angles.as_mut_ptr())
        };
        let mut out = [0.0f64; 12];
        out.copy_from_slice(&cusps[1..13]);
        (out, angles)
    }

    /// The equation of time (apparent minus mean solar time) in days.
    pub fn equation_of_time(&self, jd_ut: f64) -> Result<f64, EngineError> {
        self.use_time(jd_ut);
        let mut value = 0.0;
        let mut buffer = [0 as c_char; swe::AS_MAXCH];
        // SAFETY: the out pointer and the buffer are valid.
        let returned = unsafe { swe::swe_time_equ(jd_ut, &mut value, buffer.as_mut_ptr()) };
        if returned == swe::ERR {
            return Err(EngineError::Ephemeris(error_text(&buffer)));
        }
        Ok(value)
    }

    /// Greenwich apparent sidereal time in hours.
    pub fn sidereal_time(&self, jd_ut: f64) -> f64 {
        self.use_time(jd_ut);
        // SAFETY: plain value.
        unsafe { swe::swe_sidtime(jd_ut) }
    }

    /// The next rise or set (or transit) after `jd_ut`. `None` if the event does not happen (polar day or night).
    /// `position_flags` (for example `SEFLG_TRUEPOS`) choose the kind of body position; the ephemeris is always the data files.
    #[allow(clippy::too_many_arguments)]
    pub fn rise_trans(
        &self,
        jd_ut: f64,
        body: i32,
        event: i32,
        position_flags: i32,
        geo: [f64; 3],
        pressure: f64,
        temperature: f64,
    ) -> Result<Option<f64>, EngineError> {
        self.use_time(jd_ut);
        let mut geopos = geo;
        let mut time = 0.0;
        let mut buffer = [0 as c_char; swe::AS_MAXCH];
        // SAFETY: the arrays have the sizes that the library expects; no star name.
        let returned = unsafe {
            swe::swe_rise_trans(
                jd_ut,
                body,
                std::ptr::null_mut(),
                swe::SEFLG_SWIEPH | position_flags,
                event,
                geopos.as_mut_ptr(),
                pressure,
                temperature,
                &mut time,
                buffer.as_mut_ptr(),
            )
        };
        match returned {
            swe::ERR => Err(EngineError::Ephemeris(error_text(&buffer))),
            -2 => Ok(None),
            _ => Ok(Some(time)),
        }
    }
}

fn check_returned(returned: c_int, requested: c_int, buffer: &[c_char]) -> Result<(), EngineError> {
    if returned == swe::ERR {
        return Err(EngineError::Ephemeris(error_text(buffer)));
    }
    let wanted_files = requested & swe::SEFLG_SWIEPH != 0;
    if wanted_files && returned & swe::SEFLG_SWIEPH == 0 {
        return Err(EngineError::Ephemeris(format!(
            "the Swiss Ephemeris did not use its data files (it fell back to a less accurate model): {}",
            error_text(buffer)
        )));
    }
    Ok(())
}
