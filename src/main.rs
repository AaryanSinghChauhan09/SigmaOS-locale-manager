use sigmaos_locale_manager::{Locale, LocaleConfig, LocaleError};
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

fn state_path() -> PathBuf {
    dirs::state_dir()
        .map(|p| p.join("sigmaos/locale.json"))
        .unwrap_or_else(|| PathBuf::from("/var/lib/sigmaos/locale.json"))
}

fn load() -> LocaleConfig {
    let path = state_path();
    if path.exists() {
        LocaleConfig::from_json(&fs::read_to_string(&path).unwrap_or_default())
            .unwrap_or_else(|_| LocaleConfig::new())
    } else {
        LocaleConfig::new()
    }
}

fn save(cfg: &LocaleConfig) -> Result<(), Box<dyn std::error::Error>> {
    let path = state_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&path, cfg.to_json()?)?;
    Ok(())
}

fn usage() -> ExitCode {
    eprintln!(
        "usage: sigmaos-locale-manager <command>\n\
         commands:\n  \
         add <id> <name> <code>   register a locale\n  \
         list                      list registered locales\n  \
         set <code>                set current locale (must be registered)\n  \
         resolve <code>            show fallback-resolved locale\n  \
         chain                     show current locale fallback chain\n  \
         path                      print state file path"
    );
    ExitCode::from(2)
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        return usage();
    }
    let result: Result<(), Box<dyn std::error::Error>> = (|| {
        match args[0].as_str() {
            "add" => {
                if args.len() != 4 {
                    return Err("usage: sigmaos-locale-manager add <id> <name> <code>".into());
                }
                let mut cfg = load();
                cfg.add_locale(Locale {
                    id: args[1].clone(),
                    name: args[2].clone(),
                    code: args[3].clone(),
                })
                .map_err(|e| -> Box<dyn std::error::Error> { Box::new(e) })?;
                save(&cfg)?;
                println!("locale '{}' added", args[1]);
            }
            "list" => {
                for locale in load().list_locales() {
                    println!("{}: {} ({})", locale.id, locale.name, locale.code);
                }
            }
            "set" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-locale-manager set <code>".into());
                }
                let mut cfg = load();
                cfg.set_current(&args[1])
                    .map_err(|e| -> Box<dyn std::error::Error> { Box::new(e) })?;
                save(&cfg)?;
                println!("current locale set to '{}'", args[1]);
            }
            "resolve" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-locale-manager resolve <code>".into());
                }
                match load().resolve(&args[1]) {
                    Some(code) => println!("{code}"),
                    None => {
                        eprintln!("no registered locale satisfies '{}'", args[1]);
                        return Err(LocaleError::UnknownLocale(args[1].clone()).into());
                    }
                }
            }
            "chain" => {
                for step in load().current_chain() {
                    println!("{step}");
                }
            }
            "path" => println!("{}", state_path().display()),
            other => return Err(format!("unknown command: {other}").into()),
        }
        Ok(())
    })();
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
