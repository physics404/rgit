use std::{error::Error, fs, path::Path};
use colored::Colorize;
use flate2::{write::ZlibEncoder, Compression};
use sha1::{Digest, Sha1};

mod commands;


fn main() {
    let command = std::env::args().nth(1);
    
    let result = match command.as_deref() {
        Some("init") => init(),
        Some("add") => add(),

        _ => {
            println!("Uknown command");
            std::process::exit(1);
        }
    };
}

// first step is to get the project folder
// second step is to create ".rgit" folder
fn init() -> Result<(), Box<dyn Error>> {
    let success = "Repo initialized successfully".green();

    let project = std::env::current_dir()?;
    let rgit = project.join(".rgit");
    
    std::fs::create_dir(&rgit)?;
    println!("{}", success);

    Ok(())
}

fn add() -> Result<(), Box<dyn Error>> {
    let project = std::env::current_dir()?;

    if !Path::new(".rgit").is_dir() {
        println!("{}", "This folder is not ready, type 'rgit init' first".red());
        return Ok(());
    }

    println!("detected rgit repo");
    for entry in fs::read_dir(&project)? {
        let path = entry?.path();      // une seule fois

        // On ignore les dossiers (dont .rgit lui-même)
        if !path.is_file() {
            continue;
        }

        println!("Name: {}", path.display());
        write_blob(&path)?;
    }
    Ok(())
}

fn write_blob(file: &Path) -> std::io::Result<String> {
    let contenu = fs::read(file)?;

    let mut brut = format!("blob {}\0", contenu.len()).into_bytes();
    brut.extend_from_slice(&contenu);

    let hash: String = Sha1::digest(&brut)
        .iter()
        .map(|octet| format!("{octet:02x}"))
        .collect();

    let dossier = format!(".rgit/objects/{}", &hash[..2]);
    fs::create_dir_all(&dossier)?;
    let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
    fs::write(format!("{}/{}", dossier, &hash[2..]), enc.finish()?)?;

    Ok(hash)
}
