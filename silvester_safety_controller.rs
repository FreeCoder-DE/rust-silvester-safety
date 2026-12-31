#[derive(Debug, PartialEq)]
enum FeuerwerkKategorie {
    F1Jugendfeuerwerk,
    F2Silvesterfeuerwerk,
    F4Grossfeuerwerk, // Verboten ohne Schein!
}

struct ZuendKanal {
    id: u8,
    name: &'static str,
    kategorie: FeuerwerkKategorie,
    abstand_meter: f32,
    wind_kmh: f32,
}

fn pruefe_und_zuende(kanal: &ZuendKanal) -> Result<String, String> {
    // 1. Kategorie-Check
    if kanal.kategorie == FeuerwerkKategorie::F4Grossfeuerwerk {
        return Err(format!("ABBRUCH Kanal {}: F4-Großfeuerwerk verboten!", kanal.id));
    }
    // 2. Wind-Check (bei Sturm keine Raketen starten!)
    if kanal.wind_kmh > 35.0 {
        return Err(format!("ABBRUCH Kanal {}: Wind zu stark ({:.1} km/h)!", kanal.id, kanal.wind_kmh));
    }
    // 3. Sicherheitsabstand-Check
    let mindestabstand = match kanal.kategorie {
        FeuerwerkKategorie::F1Jugendfeuerwerk => 2.0,
        FeuerwerkKategorie::F2Silvesterfeuerwerk => 8.0,
        FeuerwerkKategorie::F4Grossfeuerwerk => 100.0,
    };

    if kanal.abstand_meter < mindestabstand {
        return Err(format!(
            "WARNUNG Kanal {}: Abstand {:.1}m zu gering (min. {:.1}m)!",
            kanal.id, kanal.abstand_meter, mindestabstand
        ));
    }

    Ok(format!(
        "ZÜNDUNG FREIGEGEBEN -> Kanal {}: '{}' (Abstand: {:.1}m, Wind: {:.1} km/h)",
        kanal.id, kanal.name, kanal.abstand_meter, kanal.wind_kmh
    ))
}

fn main() {
    println!("=== RUST SILVESTER SAFETY CONTROLLER 2026/2027 ===\n");

    let kanaele = vec![
        ZuendKanal { id: 1, name: "F1 Gold-Lichtrakete", kategorie: FeuerwerkKategorie::F1Jugendfeuerwerk, abstand_meter: 4.5, wind_kmh: 12.0 },
        ZuendKanal { id: 2, name: "F1 Crackling-Sternenwerfer", kategorie: FeuerwerkKategorie::F1Jugendfeuerwerk, abstand_meter: 1.0, wind_kmh: 12.0 },
        ZuendKanal { id: 3, name: "F2 Fontänen-Batterie Anubis", kategorie: FeuerwerkKategorie::F2Silvesterfeuerwerk, abstand_meter: 10.0, wind_kmh: 15.0 },
        ZuendKanal { id: 4, name: "Illegale Kugelbombe", kategorie: FeuerwerkKategorie::F4Grossfeuerwerk, abstand_meter: 50.0, wind_kmh: 10.0 },
    ];

    for k in &kanaele {
        match pruefe_und_zuende(k) {
            Ok(msg) => println!("[OK]     {}", msg),
            Err(err) => println!("[STOP]   {}", err),
        }
    }
}
