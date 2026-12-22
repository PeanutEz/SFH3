//! Bootstrap for the single-file Windows distribution.
use std::{
    env,
    fs::{self, File},
    io::{self, BufReader, Read, Seek, SeekFrom},
    path::{Component, Path, PathBuf},
    process::{self, Command},
};

const MAGIC: &[u8; 8] = b"SFH3PKG1";

fn number(input: &mut impl Read) -> io::Result<u64> {
    let mut bytes = [0; 8];
    input.read_exact(&mut bytes)?;
    Ok(u64::from_le_bytes(bytes))
}

fn invalid() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        "Incomplete or invalid SFH3 package",
    )
}

fn unpack(stage: &Path, input: &mut impl Read) -> io::Result<()> {
    loop {
        let length = number(input)?;
        if length == 0 {
            return Ok(());
        }
        if length > 4096 {
            return Err(invalid());
        }
        let mut path = vec![0; length as usize];
        input.read_exact(&mut path)?;
        let relative = Path::new(std::str::from_utf8(&path).map_err(|_| invalid())?);
        if relative
            .components()
            .any(|part| !matches!(part, Component::Normal(_)))
        {
            return Err(invalid());
        }
        let size = number(input)?;
        let path = stage.join(relative);
        fs::create_dir_all(path.parent().ok_or_else(invalid)?)?;
        let mut file = File::create(path)?;
        if io::copy(&mut input.take(size), &mut file)? != size {
            return Err(invalid());
        }
    }
}

fn run() -> io::Result<i32> {
    let mut input = BufReader::new(File::open(env::current_exe()?)?);
    input.seek(SeekFrom::End(-80))?;
    let offset = number(&mut input)?;
    let mut id = [0; 64];
    input.read_exact(&mut id)?;
    let mut magic = [0; 8];
    input.read_exact(&mut magic)?;
    if &magic != MAGIC || !id.iter().all(u8::is_ascii_hexdigit) {
        return Err(invalid());
    }
    let id = std::str::from_utf8(&id).map_err(|_| invalid())?;
    let base = env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(env::temp_dir)
        .join("SFH3-Rust")
        .join("packages");
    let cache = base.join(id);
    let ready = |path: &Path| {
        path.join("SFH3-Rust.exe").is_file()
            && path.join("assets/derived/scripts/ui.json").is_file()
            && path.join("Play-compatible.cmd").is_file()
    };
    if !ready(&cache) {
        fs::create_dir_all(&base)?;
        let stage = base.join(format!("{id}-{}", process::id()));
        fs::create_dir(&stage)?;
        println!(
            "Extracting Strike Force Heroes 3 to {}. First launch may take a few minutes.",
            cache.display()
        );
        let result = (|| {
            input.seek(SeekFrom::Start(offset))?;
            unpack(&stage, &mut input)?;
            if !ready(&stage) {
                return Err(invalid());
            }
            match fs::rename(&stage, &cache) {
                Err(_) if ready(&cache) => Ok(()),
                result => result,
            }
        })();
        if stage.is_dir() {
            let _ = fs::remove_dir_all(&stage);
        }
        result?;
    }
    let args: Vec<_> = env::args_os().skip(1).collect();
    let mut child = if args.is_empty() {
        let mut launcher = Command::new(env::var_os("COMSPEC").unwrap_or_else(|| "cmd.exe".into()));
        launcher.args(["/d", "/c", "Play-compatible.cmd"]);
        launcher
    } else {
        let mut game = Command::new(cache.join("SFH3-Rust.exe"));
        game.args(args);
        game
    };
    Ok(child.current_dir(cache).status()?.code().unwrap_or(1))
}

fn main() {
    match run() {
        Ok(code) => process::exit(code),
        Err(error) => {
            eprintln!("SFH3 could not start: {error}");
            if env::args_os().len() == 1 {
                eprintln!("Press Enter to close.");
                let _ = io::stdin().read_line(&mut String::new());
            }
            process::exit(1);
        }
    }
}
