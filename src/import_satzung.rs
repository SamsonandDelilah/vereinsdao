use serde::Deserialize;
use std::collections::HashMap;
use std::time::Duration;

#[derive(Deserialize)]
pub struct Satzung {
    pub vorstand: Vorstand,
    pub mitglieder: Mitglieder,
    pub versammlungen: Versammlungen,
    // ...
}

pub fn load_satzung(path: &str) -> Result<Satzung, Box<dyn std::error::Error>> {
    let content = std::fs::read_to_string(path)?;
    Ok(serde_yaml::from_str(&content)?)
}

// Usage Woche 1:
fn main() {
    let satzung = load_satzung("satzung.yaml").unwrap();
    
    // Kassier-Agent check
    if satzung.finanzen.treasury_limit_monatlich_exceeded(1000.0, 300.0) {
        println!("⚠️ Multisig nötig!");
    }
    
    println!("✅ Satzung geladen: {}€ Beitrag", satzung.mitglieder.beitrag.betrag);
}
