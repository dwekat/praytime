use std::collections::BTreeMap;

use serde::Serialize;

/// Source coordinates published with a calculation method.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Coordinates {
    pub latitude: f64,
    pub longitude: f64,
}

/// Public settings for a calculation method.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct MethodConfig {
    pub id: u8,
    pub name: &'static str,
    pub params: BTreeMap<&'static str, MethodParameter>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<Coordinates>,
}

/// An angular setting or a named or fixed-minute setting.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum MethodParameter {
    Angle(f64),
    Text(String),
}

#[derive(Clone, Copy)]
pub(super) enum Setting {
    Angle(f64),
    Minutes(f64),
}

impl Setting {
    pub(super) fn value(self) -> f64 {
        match self {
            Self::Angle(value) | Self::Minutes(value) => value,
        }
    }

    fn parameter(self) -> MethodParameter {
        match self {
            Self::Angle(value) => MethodParameter::Angle(value),
            Self::Minutes(value) => MethodParameter::Text(format!("{value} min")),
        }
    }
}

pub(super) struct Method {
    id: u8,
    name: &'static str,
    location: Option<Coordinates>,
    pub(super) fajr: f64,
    pub(super) isha: Setting,
    maghrib: Option<Setting>,
    pub(super) midnight: Option<&'static str>,
    pub(super) seasonal: bool,
}

impl Method {
    const fn new(id: u8, name: &'static str, fajr: f64, isha: Setting) -> Self {
        Self {
            id,
            name,
            fajr,
            isha,
            location: None,
            maghrib: None,
            midnight: None,
            seasonal: false,
        }
    }

    const fn with_maghrib(mut self, maghrib: Setting, midnight: Option<&'static str>) -> Self {
        self.maghrib = Some(maghrib);
        self.midnight = midnight;
        self
    }

    pub(super) fn maghrib(&self) -> Setting {
        self.maghrib.unwrap_or(Setting::Minutes(0.0))
    }

    pub(super) fn config(&self) -> MethodConfig {
        MethodConfig {
            id: self.id,
            name: self.name,
            location: self.location,
            params: self.params(),
        }
    }

    fn params(&self) -> BTreeMap<&'static str, MethodParameter> {
        if self.seasonal {
            return BTreeMap::from([("shafaq", MethodParameter::Text("general".into()))]);
        }
        let mut params = BTreeMap::from([
            ("Fajr", MethodParameter::Angle(self.fajr)),
            ("Isha", self.isha.parameter()),
        ]);
        if let Some(setting) = self.maghrib {
            params.insert("Maghrib", setting.parameter());
        }
        if let Some(midnight) = self.midnight {
            params.insert("Midnight", MethodParameter::Text(midnight.into()));
        }
        params
    }
}

const fn located_method(
    id: u8,
    name: &'static str,
    fajr: f64,
    isha: Setting,
    latitude: f64,
    longitude: f64,
) -> Method {
    let mut method = Method::new(id, name, fajr, isha);
    method.location = Some(Coordinates {
        latitude,
        longitude,
    });
    method
}

const fn moonsighting() -> Method {
    let mut method = Method::new(
        15,
        "Moonsighting Committee Worldwide (Moonsighting.com)",
        0.0,
        Setting::Angle(0.0),
    );
    method.seasonal = true;
    method
}

use Setting::{Angle, Minutes};

static METHODS: [(&str, Method); 24] = [
    (
        "MWL",
        located_method(
            3,
            "Muslim World League",
            18.0,
            Angle(17.0),
            51.5194682,
            -0.1360365,
        ),
    ),
    (
        "ISNA",
        located_method(
            2,
            "Islamic Society of North America (ISNA)",
            15.0,
            Angle(15.0),
            39.70421229999999,
            -86.39943869999999,
        ),
    ),
    (
        "EGYPT",
        located_method(
            5,
            "Egyptian General Authority of Survey",
            19.5,
            Angle(17.5),
            30.0444196,
            31.2357116,
        ),
    ),
    (
        "MAKKAH",
        located_method(
            4,
            "Umm Al-Qura University, Makkah",
            18.5,
            Minutes(90.0),
            21.3890824,
            39.8579118,
        ),
    ),
    (
        "KARACHI",
        located_method(
            1,
            "University of Islamic Sciences, Karachi",
            18.0,
            Angle(18.0),
            24.8614622,
            67.0099388,
        ),
    ),
    (
        "TEHRAN",
        located_method(
            7,
            "Institute of Geophysics, University of Tehran",
            17.7,
            Angle(14.0),
            35.6891975,
            51.3889736,
        )
        .with_maghrib(Angle(4.5), Some("JAFARI")),
    ),
    (
        "JAFARI",
        located_method(
            0,
            "Shia Ithna-Ashari, Leva Institute, Qum",
            16.0,
            Angle(14.0),
            34.6415764,
            50.8746035,
        )
        .with_maghrib(Angle(4.0), Some("JAFARI")),
    ),
    (
        "GULF",
        located_method(
            8,
            "Gulf Region",
            19.5,
            Minutes(90.0),
            24.1323638,
            53.3199527,
        ),
    ),
    (
        "KUWAIT",
        located_method(9, "Kuwait", 18.0, Angle(17.5), 29.375859, 47.9774052),
    ),
    (
        "QATAR",
        located_method(10, "Qatar", 18.0, Minutes(90.0), 25.2854473, 51.5310398),
    ),
    (
        "SINGAPORE",
        located_method(
            11,
            "Majlis Ugama Islam Singapura, Singapore",
            20.0,
            Angle(18.0),
            1.352083,
            103.819836,
        ),
    ),
    (
        "FRANCE",
        located_method(
            12,
            "Union Organization Islamic de France",
            12.0,
            Angle(12.0),
            48.856614,
            2.3522219,
        ),
    ),
    (
        "TURKEY",
        located_method(
            13,
            "Diyanet İşleri Başkanlığı, Turkey (experimental)",
            18.0,
            Angle(17.0),
            39.9333635,
            32.8597419,
        ),
    ),
    (
        "RUSSIA",
        located_method(
            14,
            "Spiritual Administration of Muslims of Russia",
            16.0,
            Angle(15.0),
            54.73479099999999,
            55.9578555,
        ),
    ),
    ("MOONSIGHTING", moonsighting()),
    (
        "DUBAI",
        located_method(
            16,
            "Dubai (experimental)",
            18.2,
            Angle(18.2),
            25.0762677,
            55.087404,
        ),
    ),
    (
        "JAKIM",
        located_method(
            17,
            "Jabatan Kemajuan Islam Malaysia (JAKIM)",
            20.0,
            Angle(18.0),
            3.139003,
            101.686855,
        ),
    ),
    (
        "TUNISIA",
        located_method(18, "Tunisia", 18.0, Angle(18.0), 36.8064948, 10.1815316),
    ),
    (
        "ALGERIA",
        located_method(19, "Algeria", 18.0, Angle(17.0), 36.753768, 3.0587561),
    ),
    (
        "KEMENAG",
        located_method(
            20,
            "Kementerian Agama Republik Indonesia",
            20.0,
            Angle(18.0),
            -6.2087634,
            106.845599,
        ),
    ),
    (
        "MOROCCO",
        located_method(21, "Morocco", 19.0, Angle(17.0), 33.9715904, -6.8498129),
    ),
    (
        "PORTUGAL",
        located_method(
            22,
            "Comunidade Islamica de Lisboa",
            18.0,
            Minutes(77.0),
            38.7222524,
            -9.1393366,
        )
        .with_maghrib(Minutes(3.0), None),
    ),
    (
        "JORDAN",
        located_method(
            23,
            "Ministry of Awqaf, Islamic Affairs and Holy Places, Jordan",
            18.0,
            Angle(18.0),
            31.9461222,
            35.923844,
        )
        .with_maghrib(Minutes(5.0), None),
    ),
    ("CUSTOM", Method::new(99, "Custom", 15.0, Angle(15.0))),
];

pub(super) fn find(code: &str) -> Option<&'static Method> {
    METHODS
        .iter()
        .find_map(|(name, method)| (*name == code).then_some(method))
}
