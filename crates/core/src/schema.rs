//! Formulardefinitionen: versioniert, validierbar, exportierbar.

use crate::{Error, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Item {
    pub oid: String,
    pub label: String,
    pub kind: Kind,
    #[serde(default)]
    pub required: bool,
    #[serde(default)]
    pub min: Option<f64>,
    #[serde(default)]
    pub max: Option<f64>,
    #[serde(default)]
    pub options: Vec<String>,
    #[serde(default)]
    pub safety: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Num,
    Text,
    Bool,
    Code,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct FormDef {
    pub id: String,
    pub version: u32,
    pub title: String,
    pub items: Vec<Item>,
}

impl FormDef {
    pub fn item(&self, oid: &str) -> Option<&Item> {
        self.items.iter().find(|i| i.oid == oid)
    }

    /// Validiert eine Item-Map gegen diese Definition.
    pub fn validate(&self, values: &BTreeMap<String, String>) -> Result<()> {
        let mut errors = Vec::new();

        for key in values.keys() {
            if self.item(key).is_none() {
                errors.push(format!("unbekanntes Item: {key}"));
            }
        }

        for item in &self.items {
            match values.get(&item.oid) {
                Some(value) if !value.trim().is_empty() => {
                    if let Err(e) = item.check_value(value) {
                        errors.push(format!("{}: {e}", item.oid));
                    }
                }
                _ => {
                    if item.required {
                        errors.push(format!("{}: Pflichtfeld fehlt", item.oid));
                    }
                }
            }
        }

        if errors.is_empty() {
            Ok(())
        } else {
            Err(Error::Validation(errors))
        }
    }
}

impl Item {
    fn check_value(&self, value: &str) -> std::result::Result<(), String> {
        match self.kind {
            Kind::Num => {
                let n: f64 = value.parse().map_err(|_| "keine Zahl".to_string())?;
                if !n.is_finite() {
                    return Err("keine endliche Zahl".into());
                }
                if let Some(min) = self.min {
                    if n < min {
                        return Err(format!("unter Minimum {min}"));
                    }
                }
                if let Some(max) = self.max {
                    if n > max {
                        return Err(format!("über Maximum {max}"));
                    }
                }
                Ok(())
            }
            Kind::Text => {
                if value.chars().count() > 500 {
                    Err("zu lang (max. 500 Zeichen)".into())
                } else {
                    Ok(())
                }
            }
            Kind::Bool => match value {
                "true" | "false" => Ok(()),
                _ => Err("kein boolescher Wert".into()),
            },
            Kind::Code => {
                if self.options.iter().any(|o| o == value) {
                    Ok(())
                } else {
                    Err(format!("ungültiger Code: {value}"))
                }
            }
        }
    }
}

/// Beispielformular für den vertikalen Durchstich (P1).
pub fn demo_form() -> FormDef {
    FormDef {
        id: "visit-baseline".into(),
        version: 1,
        title: "Basisvisite".into(),
        items: vec![
            Item {
                oid: "VITAL.SYS".into(),
                label: "Systolischer Blutdruck (mmHg)".into(),
                kind: Kind::Num,
                required: true,
                min: Some(60.0),
                max: Some(260.0),
                options: vec![],
                safety: true,
            },
            Item {
                oid: "VITAL.DIA".into(),
                label: "Diastolischer Blutdruck (mmHg)".into(),
                kind: Kind::Num,
                required: true,
                min: Some(30.0),
                max: Some(180.0),
                options: vec![],
                safety: true,
            },
            Item {
                oid: "VITAL.HR".into(),
                label: "Herzfrequenz (/min)".into(),
                kind: Kind::Num,
                required: true,
                min: Some(20.0),
                max: Some(250.0),
                options: vec![],
                safety: true,
            },
            Item {
                oid: "SYMP.DYSPNEA".into(),
                label: "Dyspnoe seit letzter Visite".into(),
                kind: Kind::Bool,
                required: true,
                min: None,
                max: None,
                options: vec![],
                safety: true,
            },
            Item {
                oid: "SYMP.SEVERITY".into(),
                label: "Schweregrad".into(),
                kind: Kind::Code,
                required: false,
                min: None,
                max: None,
                options: vec!["leicht".into(), "mittel".into(), "schwer".into()],
                safety: false,
            },
            Item {
                oid: "NOTE".into(),
                label: "Anmerkung".into(),
                kind: Kind::Text,
                required: false,
                min: None,
                max: None,
                options: vec![],
                safety: false,
            },
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn values(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }

    #[test]
    fn accepts_valid_payload() {
        let f = demo_form();
        let v = values(&[
            ("VITAL.SYS", "120"),
            ("VITAL.DIA", "80"),
            ("VITAL.HR", "64"),
            ("SYMP.DYSPNEA", "false"),
        ]);
        assert!(f.validate(&v).is_ok());
    }

    #[test]
    fn rejects_missing_required() {
        let f = demo_form();
        let v = values(&[("VITAL.SYS", "120")]);
        let err = f.validate(&v).unwrap_err().to_string();
        assert!(err.contains("Pflichtfeld"));
    }

    #[test]
    fn rejects_range_and_unknown() {
        let f = demo_form();
        let v = values(&[
            ("VITAL.SYS", "999"),
            ("VITAL.DIA", "80"),
            ("VITAL.HR", "64"),
            ("SYMP.DYSPNEA", "false"),
            ("HACK", "x"),
        ]);
        let err = f.validate(&v).unwrap_err().to_string();
        assert!(err.contains("Maximum"));
        assert!(err.contains("unbekanntes Item"));
    }
}
