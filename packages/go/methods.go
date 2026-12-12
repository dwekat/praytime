package praytime

import "fmt"

// Coordinates holds the source location associated with a calculation method.
type Coordinates struct {
	Latitude  float64 `json:"latitude"`
	Longitude float64 `json:"longitude"`
}

// MethodConfig describes the parameters published for a calculation method.
type MethodConfig struct {
	ID       int            `json:"id"`
	Name     string         `json:"name"`
	Params   map[string]any `json:"params"`
	Location *Coordinates   `json:"location,omitempty"`
}

type setting struct {
	value   float64
	minutes bool
}

func angle(value float64) setting   { return setting{value: value} }
func minutes(value float64) setting { return setting{value: value, minutes: true} }

func (s setting) parameter() any {
	if s.minutes {
		return fmt.Sprintf("%g min", s.value)
	}
	return s.value
}

type method struct {
	id       int
	name     string
	location *Coordinates
	fajr     float64
	isha     setting
	maghrib  *setting
	midnight string
	seasonal bool
}

func locatedMethod(id int, name string, fajr float64, isha setting, latitude, longitude float64) method {
	return method{id: id, name: name, fajr: fajr, isha: isha, location: &Coordinates{latitude, longitude}}
}

func (m method) withMaghrib(maghrib setting, midnight string) method {
	m.maghrib = &maghrib
	m.midnight = midnight
	return m
}

var methods = map[string]method{
	"MWL":          locatedMethod(3, "Muslim World League", 18, angle(17), 51.5194682, -0.1360365),
	"ISNA":         locatedMethod(2, "Islamic Society of North America (ISNA)", 15, angle(15), 39.70421229999999, -86.39943869999999),
	"EGYPT":        locatedMethod(5, "Egyptian General Authority of Survey", 19.5, angle(17.5), 30.0444196, 31.2357116),
	"MAKKAH":       locatedMethod(4, "Umm Al-Qura University, Makkah", 18.5, minutes(90), 21.3890824, 39.8579118),
	"KARACHI":      locatedMethod(1, "University of Islamic Sciences, Karachi", 18, angle(18), 24.8614622, 67.0099388),
	"TEHRAN":       locatedMethod(7, "Institute of Geophysics, University of Tehran", 17.7, angle(14), 35.6891975, 51.3889736).withMaghrib(angle(4.5), "JAFARI"),
	"JAFARI":       locatedMethod(0, "Shia Ithna-Ashari, Leva Institute, Qum", 16, angle(14), 34.6415764, 50.8746035).withMaghrib(angle(4), "JAFARI"),
	"GULF":         locatedMethod(8, "Gulf Region", 19.5, minutes(90), 24.1323638, 53.3199527),
	"KUWAIT":       locatedMethod(9, "Kuwait", 18, angle(17.5), 29.375859, 47.9774052),
	"QATAR":        locatedMethod(10, "Qatar", 18, minutes(90), 25.2854473, 51.5310398),
	"SINGAPORE":    locatedMethod(11, "Majlis Ugama Islam Singapura, Singapore", 20, angle(18), 1.352083, 103.819836),
	"FRANCE":       locatedMethod(12, "Union Organization Islamic de France", 12, angle(12), 48.856614, 2.3522219),
	"TURKEY":       locatedMethod(13, "Diyanet İşleri Başkanlığı, Turkey (experimental)", 18, angle(17), 39.9333635, 32.8597419),
	"RUSSIA":       locatedMethod(14, "Spiritual Administration of Muslims of Russia", 16, angle(15), 54.73479099999999, 55.9578555),
	"MOONSIGHTING": {id: 15, name: "Moonsighting Committee Worldwide (Moonsighting.com)", seasonal: true},
	"DUBAI":        locatedMethod(16, "Dubai (experimental)", 18.2, angle(18.2), 25.0762677, 55.087404),
	"JAKIM":        locatedMethod(17, "Jabatan Kemajuan Islam Malaysia (JAKIM)", 20, angle(18), 3.139003, 101.686855),
	"TUNISIA":      locatedMethod(18, "Tunisia", 18, angle(18), 36.8064948, 10.1815316),
	"ALGERIA":      locatedMethod(19, "Algeria", 18, angle(17), 36.753768, 3.0587561),
	"KEMENAG":      locatedMethod(20, "Kementerian Agama Republik Indonesia", 20, angle(18), -6.2087634, 106.845599),
	"MOROCCO":      locatedMethod(21, "Morocco", 19, angle(17), 33.9715904, -6.8498129),
	"PORTUGAL":     locatedMethod(22, "Comunidade Islamica de Lisboa", 18, minutes(77), 38.7222524, -9.1393366).withMaghrib(minutes(3), ""),
	"JORDAN":       locatedMethod(23, "Ministry of Awqaf, Islamic Affairs and Holy Places, Jordan", 18, angle(18), 31.9461222, 35.923844).withMaghrib(minutes(5), ""),
	"CUSTOM":       {id: 99, name: "Custom", fajr: 15, isha: angle(15)},
}

func (m method) config() MethodConfig {
	config := MethodConfig{ID: m.id, Name: m.name}
	if m.location != nil {
		location := *m.location
		config.Location = &location
	}
	if m.seasonal {
		config.Params = map[string]any{"shafaq": "general"}
		return config
	}
	config.Params = map[string]any{"Fajr": m.fajr, "Isha": m.isha.parameter()}
	if m.maghrib != nil {
		config.Params["Maghrib"] = m.maghrib.parameter()
	}
	if m.midnight != "" {
		config.Params["Midnight"] = m.midnight
	}
	return config
}

func (m method) maghribSetting() setting {
	if m.maghrib != nil {
		return *m.maghrib
	}
	return minutes(0)
}
