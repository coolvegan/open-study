//! Minimaler ODM-1.3-Export (Snapshot) für den vertikalen Durchstich.

use crate::event::Event;
use crate::schema::FormDef;
use std::collections::BTreeMap;

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

/// Exportiert ent- bzw. verschlüsselte Ereignisse als ODM-XML.
/// `events` müssen die Items enthalten (nur im Exportpfad entschlüsselt).
pub fn to_odm(study_id: &str, form: &FormDef, events: &[Event]) -> String {
    let mut out = String::new();
    out.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    out.push_str(&format!(
        "<ODM xmlns=\"http://www.cdisc.org/ns/odm/v1.3\" ODMVersion=\"1.3\" FileType=\"Snapshot\" \
         FileOID=\"{}\" CreationDateTime=\"1970-01-01T00:00:00Z\">\n",
        esc(study_id)
    ));
    out.push_str(&format!("  <Study OID=\"{}\">\n", esc(study_id)));
    out.push_str("    <GlobalVariables><StudyName>Studytech</StudyName><StudyDescription>P1</StudyDescription>\
                  <ProtocolName>P1</ProtocolName></GlobalVariables>\n");
    out.push_str("    <MetaDataVersion OID=\"MDV.1\" Name=\"P1\">\n");
    for item in &form.items {
        let datatype = match item.kind {
            crate::schema::Kind::Num => "float",
            crate::schema::Kind::Bool => "boolean",
            _ => "text",
        };
        out.push_str(&format!(
            "      <ItemDef OID=\"{}\" Name=\"{}\" DataType=\"{}\"/>\n",
            esc(&item.oid),
            esc(&item.oid),
            datatype
        ));
    }
    out.push_str("    </MetaDataVersion>\n");

    let mut by_subject: BTreeMap<&str, Vec<&Event>> = BTreeMap::new();
    for event in events {
        by_subject
            .entry(event.subject.as_str())
            .or_default()
            .push(event);
    }

    out.push_str("    <ClinicalData StudyOID=\"");
    out.push_str(&esc(study_id));
    out.push_str("\" MetaDataVersionOID=\"MDV.1\">\n");
    for (subject, subject_events) in by_subject {
        out.push_str(&format!(
            "      <SubjectData SubjectKey=\"{}\">\n",
            esc(subject)
        ));
        for event in subject_events {
            out.push_str(&format!(
                "        <StudyEventData StudyEventOID=\"{}\" StudyEventRepeatKey=\"{}\">\n",
                esc(&event.visit),
                esc(&event.id)
            ));
            out.push_str(&format!(
                "          <FormData FormOID=\"{}\" FormRepeatKey=\"1\">\n",
                esc(&event.form_id)
            ));
            out.push_str(&format!(
                "            <ItemGroupData ItemGroupOID=\"{}\">\n",
                esc(&event.form_id)
            ));
            for (oid, value) in &event.items {
                out.push_str(&format!(
                    "              <ItemData ItemOID=\"{}\" Value=\"{}\"/>\n",
                    esc(oid),
                    esc(value)
                ));
            }
            out.push_str(
                "            </ItemGroupData>\n          </FormData>\n        </StudyEventData>\n",
            );
        }
        out.push_str("      </SubjectData>\n");
    }
    out.push_str("    </ClinicalData>\n  </Study>\n</ODM>\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::event::Source;
    use crate::schema::demo_form;

    #[test]
    fn exports_subject_and_items() {
        let mut items = BTreeMap::new();
        items.insert("VITAL.SYS".into(), "120".into());
        let e = Event {
            id: "e-1".into(),
            study_id: "ST-1".into(),
            subject: "S-1".into(),
            form_id: "visit-baseline".into(),
            form_version: 1,
            visit: "V1".into(),
            source: Source::App,
            entered_by_role: "nurse".into(),
            device_time: None,
            server_time: "1".into(),
            knowledge_time: None,
            revises_event_id: None,
            items,
        };
        let xml = to_odm("ST-1", &demo_form(), &[e]);
        assert!(xml.contains("SubjectKey=\"S-1\""));
        assert!(xml.contains("ItemOID=\"VITAL.SYS\" Value=\"120\""));
    }
}
