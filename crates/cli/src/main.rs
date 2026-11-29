//! Studytech CLI: init, enroll, add, seed, export, verify, odm, shred, demo.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use studytech_core::archive;
use studytech_core::backup;
use studytech_core::event::{now, Event, Source};
use studytech_core::odm;
use studytech_core::schema::demo_form;
use studytech_core::store::{load_or_create_kek, Store};

const STUDY_ID: &str = "ST-DEMO";

fn store(dir: &Path) -> Result<Store, Box<dyn std::error::Error>> {
    let kek = load_or_create_kek(dir.join("kek.bin"))?;
    Ok(Store::open(dir.join("study.db"), kek, STUDY_ID)?)
}

fn items(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
}

fn make_event(subject: &str, visit: &str, values: BTreeMap<String, String>) -> Event {
    Event {
        id: String::new(),
        study_id: STUDY_ID.into(),
        subject: subject.into(),
        form_id: "visit-baseline".into(),
        form_version: 1,
        visit: visit.into(),
        source: Source::App,
        entered_by_role: "nurse".into(),
        device_time: Some(now()),
        server_time: String::new(),
        knowledge_time: None,
        revises_event_id: None,
        items: values,
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("Fehler: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(String::as_str).unwrap_or("help");

    match cmd {
        "init" => {
            let dir = dir_arg(&args, 1)?;
            std::fs::create_dir_all(&dir)?;
            let s = store(&dir)?;
            s.put_form(&demo_form())?;
            println!("initialisiert: {}", dir.display());
            println!("formular: {} v{}", demo_form().id, demo_form().version);
        }
        "enroll" => {
            let dir = dir_arg(&args, 1)?;
            let site = args.get(2).cloned().unwrap_or_else(|| "Z01".into());
            let s = store(&dir)?;
            println!("{}", s.enroll(&site)?);
        }
        "add" => {
            let dir = dir_arg(&args, 1)?;
            let subject = args.get(2).ok_or("Subjekt fehlt")?;
            let sys = args.get(3).cloned().unwrap_or_else(|| "120".into());
            let dia = args.get(4).cloned().unwrap_or_else(|| "80".into());
            let hr = args.get(5).cloned().unwrap_or_else(|| "64".into());
            let s = store(&dir)?;
            let event = make_event(
                subject,
                "V1",
                items(&[
                    ("VITAL.SYS", &sys),
                    ("VITAL.DIA", &dia),
                    ("VITAL.HR", &hr),
                    ("SYMP.DYSPNEA", "false"),
                ]),
            );
            let stored = s.append_event(event)?;
            println!("{} {}", stored.event.id, stored.hash);
        }
        "seed" => {
            let dir = dir_arg(&args, 1)?;
            let s = store(&dir)?;
            s.put_form(&demo_form())?;
            for i in 0..10 {
                let subject = s.enroll(&format!("Z0{}", (i % 3) + 1))?;
                for visit in ["V1", "V2"] {
                    let event = make_event(
                        &subject,
                        visit,
                        items(&[
                            ("VITAL.SYS", &(110 + i * 3).to_string()),
                            ("VITAL.DIA", &(70 + i).to_string()),
                            ("VITAL.HR", &(60 + i).to_string()),
                            ("SYMP.DYSPNEA", if i % 4 == 0 { "true" } else { "false" }),
                            ("SYMP.SEVERITY", if i % 4 == 0 { "leicht" } else { "" }),
                        ]),
                    );
                    s.append_event(event)?;
                }
            }
            println!(
                "seed: {} Ereignisse, {} Audit-Einträge",
                s.event_count()?,
                s.audit_count()?
            );
        }
        "export" => {
            let dir = dir_arg(&args, 1)?;
            let out = PathBuf::from(args.get(2).ok_or("Zielpfad fehlt")?);
            let s = store(&dir)?;
            let events = s.events()?;
            let bytes = archive::build(STUDY_ID, &events, &now())?;
            std::fs::write(&out, &bytes)?;
            let report = archive::verify(&bytes)?;
            println!(
                "export: {} Ereignisse, merkle {}, ok={}",
                report.events, report.merkle_root, report.ok
            );
        }
        "verify" => {
            let path = args.get(1).ok_or("Archivpfad fehlt")?;
            let bytes = std::fs::read(path)?;
            let report = archive::verify(&bytes)?;
            println!(
                "verify: ok={} ereignisse={} merkle={}",
                report.ok, report.events, report.merkle_root
            );
            for p in &report.problems {
                println!("  - {p}");
            }
            if !report.ok {
                return Err("Archivprüfung fehlgeschlagen".into());
            }
        }
        "odm" => {
            let dir = dir_arg(&args, 1)?;
            let out = PathBuf::from(args.get(2).ok_or("Zielpfad fehlt")?);
            let s = store(&dir)?;
            let mut events = Vec::new();
            for stored in s.events()? {
                events.push(s.decrypt_event(&stored)?);
            }
            let xml = odm::to_odm(STUDY_ID, &demo_form(), &events);
            std::fs::write(&out, xml)?;
            println!("odm: {} Ereignisse nach {}", events.len(), out.display());
        }
        "shred" => {
            let dir = dir_arg(&args, 1)?;
            let subject = args.get(2).ok_or("Subjekt fehlt")?;
            let s = store(&dir)?;
            s.shred(subject)?;
            println!("geschreddert: {subject}");
        }
        "backup" => {
            let dir = dir_arg(&args, 1)?;
            let out = PathBuf::from(args.get(2).ok_or("Zielpfad fehlt")?);
            let s = store(&dir)?;
            let tmp = dir.join("snapshot.db");
            let _ = std::fs::remove_file(&tmp);
            s.vacuum_into(&tmp)?;
            let plain = std::fs::read(&tmp)?;
            std::fs::remove_file(&tmp)?;
            let key = load_or_create_kek(dir.join("backup.key"))?;
            let sealed = backup::seal(&key, &plain)?;
            std::fs::write(&out, &sealed)?;
            println!(
                "backup: {} ({} Bytes verschlüsselt)",
                out.display(),
                sealed.len()
            );
        }
        "restore" => {
            let file = args.get(1).ok_or("Backup-Datei fehlt")?;
            let dir = dir_arg(&args, 2)?;
            std::fs::create_dir_all(&dir)?;
            let key = load_or_create_kek(dir.join("backup.key"))?;
            let sealed = std::fs::read(file)?;
            let plain = backup::open(&key, &sealed)?;
            std::fs::write(dir.join("study.db"), plain)?;
            println!("restore: {} -> {}", file, dir.display());
        }
        "demo" => {
            let dir = dir_arg(&args, 1)?;
            demo(&dir)?;
        }
        _ => {
            println!("studytech <init|enroll|add|seed|export|verify|odm|shred|backup|restore|demo> <dir> [args]");
        }
    }
    Ok(())
}

fn dir_arg(args: &[String], idx: usize) -> Result<PathBuf, Box<dyn std::error::Error>> {
    Ok(PathBuf::from(args.get(idx).ok_or("Verzeichnis fehlt")?))
}

fn demo(dir: &Path) -> Result<(), Box<dyn std::error::Error>> {
    std::fs::create_dir_all(dir)?;
    let s = store(dir)?;
    s.put_form(&demo_form())?;
    let subject = s.enroll("Z01")?;
    let event = make_event(
        &subject,
        "V1",
        items(&[
            ("VITAL.SYS", "118"),
            ("VITAL.DIA", "76"),
            ("VITAL.HR", "62"),
            ("SYMP.DYSPNEA", "false"),
        ]),
    );
    let stored = s.append_event(event)?;
    println!("1. Ereignis angelegt: {}", stored.event.id);

    let events = s.events()?;
    let bytes = archive::build(STUDY_ID, &events, &now())?;
    let report = archive::verify(&bytes)?;
    println!(
        "2. Archiv gebaut, verify ok={} merkle={}",
        report.ok, report.merkle_root
    );

    let mut tampered = bytes.clone();
    if let Some(pos) = tampered.iter().position(|b| *b == b'"') {
        tampered[pos] = b'x';
    }
    let tamper_report = archive::verify(&tampered);
    match tamper_report {
        Ok(r) if !r.ok => println!("3. Manipulation erkannt: {:?}", r.problems.first()),
        Ok(_) => println!("3. FEHLER: Manipulation nicht erkannt"),
        Err(_) => println!("3. Manipulation erkannt (Archiv unlesbar)"),
    }

    s.shred(&subject)?;
    let after = s.decrypt_event(&stored);
    println!(
        "4. Crypto-Shredding: Entschlüsselung {}",
        if after.is_err() {
            "verweigert (erwartet)"
        } else {
            "MÖGLICH (Fehler)"
        }
    );

    let out = dir.join("archive.tar");
    std::fs::write(&out, &bytes)?;
    println!("5. Archiv geschrieben: {}", out.display());
    Ok(())
}
