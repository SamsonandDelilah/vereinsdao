use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;
use chrono::{DateTime, Utc};

// 1. Nested Address (flexibel)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Address {
    pub street: String,
    pub house_number: String,
    pub zip_code: String,
    pub city: String,
    pub state: String,
    pub country: String,
}

// 2. Flexibles Social Media (HashMap<String, String>)
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SocialMedia {
    pub platforms: HashMap<String, String>,  // "x.com" → "@ben_tt", "instagram" → "@ben_tt"
}

// 3. Flexible Metadata (JSON String → serde_json)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Metadata(String);  // "{\"notizen\": \"Vorstand\"}"

impl Metadata {
    pub fn as_json(&self) -> serde_json::Value {
        serde_json::from_str(&self.0).unwrap_or_default()
    }
}

// 4. Haupt-Entity: Member
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Member {
    pub id: Uuid,
    pub last_name: String,
    pub first_name: String,
    pub email: String,
    pub phone: String,
    pub role: String,              // "Obmann", "Mitglied"
    pub permissions: Vec<String>,  // ["vorstand", "kassier"]
    pub status: String,            // "ACTIVE", "INACTIVE"
    pub joined_at: DateTime<Utc>,
    pub address: Address,
    pub social_media: SocialMedia,
    pub metadata: Option<Metadata>,
}

// 5. CSV Import (angepasst)
use csv::ReaderBuilder;
use std::fs::File;

pub fn import_members(path: &str) -> Result<Vec<Member>, Box<dyn std::error::Error>> {
    let file = File::open(path)?;
    let mut rdr = ReaderBuilder::new().from_reader(file);

    let mut members = Vec::new();
    for result in rdr.deserialize() {
        let row: HashMap<String, String> = result?;
        
        let member = Member {
            id: Uuid::parse_str(&row["UUID"])?,
            last_name: row["Nachname"].clone(),
            first_name: row["Vorname"].clone(),
            email: row["email"].clone(),
            phone: row["Telefon"].clone(),
            role: row["Rolle"].clone(),
            permissions: row["Berechtigungen"].split(",").map(|s| s.trim().to_string()).collect(),
            status: row["Status"].clone(),
            joined_at: DateTime::parse_from_rfc3339(&row["Eintrittsdatum"])?,
            address: Address {
                street: row["Adresse"].clone(),
                house_number: row["Hausnummer"].clone(),
                zip_code: row["Postleitzahl"].clone(),
                city: "Wien".to_string(),  // Default
                state: row["Bundesland"].clone(),
                country: row["Staat"].clone(),
            },
            social_media: SocialMedia {
                platforms: row["X.com"].split(",")
                    .filter(|s| !s.is_empty())
                    .map(|s| ("x.com".to_string(), s.trim().to_string()))
                    .collect(),
            },
            metadata: if row["Metadaten"].is_empty() {
                None
            } else {
                Some(Metadata(row["Metadaten"].clone()))
            },
        };
        members.push(member);
    }
    Ok(members)
}
