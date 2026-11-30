use std::env; use std::fs; use std::path::PathBuf;
fn state_path() -> PathBuf { dirs::state_dir().map(|p| p.join("sigmaos/locale.json")).unwrap_or_else(|| PathBuf::from("/var/lib/sigmaos/locale.json"))) }
fn load() -> sigmaos_locale_manager::LocaleConfig {
    let path = state_path();
    if path.exists() { sigmaos_locale_manager::LocaleConfig::from_json(&fs::read_to_string(&path).unwrap_or_default()).unwrap_or_default() }
    else { sigmaos_locale_manager::LocaleConfig::new() }
}
fn save(cfg: &sigmaos_locale_manager::LocaleConfig) -> Result<(), Box<dyn std::error::Error>> {
    let path = state_path();
    if let Some(parent) = path.parent() { fs::create_dir_all(parent)?; }
    fs::write(&path, cfg.to_json()?)?;
    Ok(())
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() { eprintln!("usage: sigmaos-locale-manager <command>\ncommands: add list set path"); return Ok(()); }
    match args[0].as_str() {
        "add" => {
            if args.len() < 4 { return Err("usage: sigmaos-locale-manager add <id> <name> <code>".into()); }
            let mut cfg = load();
            cfg.add_locale(sigmaos_locale_manager::Locale { id: args[1].clone(), name: args[2].clone(), code: args[3].clone() })?;
            save(&cfg)?;
            println!("locale '{}' added", args[1]);
        }
        "list" => { for locale in load().list_locales() { println!("{}: {} ({})", locale.id, locale.name, locale.code); } }
        "set" => {
            if args.len() != 2 { return Err("usage: sigmaos-locale-manager set <code>".into()); }
            let mut cfg = load();
            cfg.current = args[1].clone();
            save(&cfg)?;
            println!("current locale set to '{}'", args[1]);
        }
        "path" => println!("{}", state_path().display()),
        _ => return Err(format!("unknown command: {}", args[0]).into()),
    }
    Ok(())
}
