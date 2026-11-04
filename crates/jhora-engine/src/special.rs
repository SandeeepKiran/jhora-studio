//! Special points of the body table that come from the positions of the chart: upagrahas of the Sun,
//! Bhrigu Bindu, sphutas, Sree Lagna, and the lagnas that move from sunrise at a fixed speed.
//!
//! Each rule was checked first by hand on a fake chart, then on the development set (`docs\02-jhora-facts.md`).
//! - Dhooma = Sun + 133°20′; Vyatipata = 360° − Dhooma; Parivesha = Vyatipata + 180°;
//!   Indra Chapa = 360° − Parivesha; Upaketu = Indra Chapa + 16°40′.
//! - Bhrigu Bindu = halfway from Rahu to the Moon (in the order of the signs).
//! - Tithi Sphuta = Moon − Sun. Yoga Sphuta (Sun-Moon) = Sun + Moon. Yoga Sphuta = that + 93°20′.
//!   Avayoga Sphuta = Yoga Sphuta + 186°40′. Rahu Tithi Sphuta = Rahu − Sun.
//! - Beeja Sphuta = Sun + Venus + Jupiter. Kshetra Sphuta = Moon + Mars + Jupiter.
//! - Sree Lagna = Lagna + (the part of the Moon's nakshatra that the Moon has passed) × 360°.
//! - Bhava, Hora and Ghati Lagna = the Sun at sunrise + 6°, 12° and 30° for each ghati after sunrise.

use crate::chart::{BodyId, Chart};
use crate::zodiac::{NAKSHATRA_SPAN, normalize};

/// One special point: JHora's row name and the sidereal longitude.
#[derive(Debug, Clone, PartialEq)]
pub struct SpecialPoint {
    pub name: &'static str,
    pub longitude: f64,
}

/// The points that need only the chart. `sun_at_sunrise` = JHora's sidereal Sun at the sunrise of the Vedic day.
pub fn calculate(chart: &Chart, sun_at_sunrise: Option<f64>) -> Vec<SpecialPoint> {
    let at = |id: BodyId| chart.body(id).longitude;
    let (sun, moon, mars, jupiter, venus, rahu, lagna) =
        (at(BodyId::Sun), at(BodyId::Moon), at(BodyId::Mars), at(BodyId::Jupiter), at(BodyId::Venus), at(BodyId::Rahu), at(BodyId::Lagna));

    let dhooma = sun + 133.0 + 20.0 / 60.0;
    let vyatipata = 360.0 - normalize(dhooma);
    let parivesha = vyatipata + 180.0;
    let indra_chapa = 360.0 - normalize(parivesha);
    let upaketu = indra_chapa + 16.0 + 40.0 / 60.0;

    let moon_passed = (moon / NAKSHATRA_SPAN).fract();
    let yoga_sun_moon = sun + moon;
    let yoga = yoga_sun_moon + 93.0 + 20.0 / 60.0;

    let mut points = vec![
        SpecialPoint { name: "Sree Lagna", longitude: lagna + moon_passed * 360.0 },
        SpecialPoint { name: "Bhrigu Bindu", longitude: rahu + normalize(moon - rahu) / 2.0 },
        SpecialPoint { name: "Dhooma", longitude: dhooma },
        SpecialPoint { name: "Vyatipata", longitude: vyatipata },
        SpecialPoint { name: "Parivesha", longitude: parivesha },
        SpecialPoint { name: "Indra Chapa", longitude: indra_chapa },
        SpecialPoint { name: "Upaketu", longitude: upaketu },
        SpecialPoint { name: "Tithi Sphuta", longitude: moon - sun },
        SpecialPoint { name: "Yoga Sphuta (Sun-Moon)", longitude: yoga_sun_moon },
        SpecialPoint { name: "Rahu Tithi Sphuta", longitude: rahu - sun },
        SpecialPoint { name: "Kshetra Sphuta", longitude: moon + mars + jupiter },
        SpecialPoint { name: "Beeja Sphuta", longitude: sun + venus + jupiter },
        SpecialPoint { name: "Yoga Sphuta", longitude: yoga },
        SpecialPoint { name: "Avayoga Sphuta", longitude: yoga + 186.0 + 40.0 / 60.0 },
    ];
    if let Some(sun_rise) = sun_at_sunrise {
        let ghatis = chart.janma_ghatis;
        points.push(SpecialPoint { name: "Bhava Lagna", longitude: sun_rise + ghatis * 6.0 });
        points.push(SpecialPoint { name: "Hora Lagna", longitude: sun_rise + ghatis * 12.0 });
        points.push(SpecialPoint { name: "Ghati Lagna", longitude: sun_rise + ghatis * 30.0 });
    }
    for point in &mut points {
        point.longitude = normalize(point.longitude);
    }
    points
}
