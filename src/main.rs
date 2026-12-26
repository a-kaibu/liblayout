use anyhow::{Context, Result, ensure};
use clap::{Parser, Subcommand};
use liblayout::{Canvas, Compiler, Source};
use std::{
    collections::BTreeMap,
    fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
};

#[derive(Parser)]
#[command(version, about)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Compile a scene to libplacebo JSON. Use "-" to read from stdin.
    Compile {
        scene: PathBuf,
        #[arg(long,value_name="WxH",value_parser=size)]
        size: (u32, u32),
        #[arg(long,value_name="NUM[/DEN]",value_parser=rate)]
        fps: (u32, u32),
        /// Supply post-filter dimensions and optional sample aspect ratio.
        #[arg(long = "input", value_name = "NAME=WxH[@SAR_NUM/SAR_DEN]")]
        inputs: Vec<String>,
        /// Destination JSON. Defaults to stdout for scenes without text.
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
}
fn size(v: &str) -> Result<(u32, u32)> {
    let (w, h) = v.split_once('x').context("expected WxH")?;
    Ok((w.parse()?, h.parse()?))
}
fn rate(v: &str) -> Result<(u32, u32)> {
    let (n, d) = v.split_once('/').unwrap_or((v, "1"));
    let pair = (n.parse()?, d.parse()?);
    ensure!(pair.0 > 0 && pair.1 > 0, "expected a positive ratio");
    Ok(pair)
}
fn atomic_write(path: &Path, data: &[u8], replace: bool) -> Result<()> {
    let dir = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut file = tempfile::NamedTempFile::new_in(dir)?;
    file.write_all(data)?;
    if replace {
        file.persist(path)?;
    } else {
        file.persist_noclobber(path).with_context(|| {
            format!("cannot create {}; choose a new output stem", path.display())
        })?;
    }
    Ok(())
}

fn main() -> Result<()> {
    let Command::Compile {
        scene,
        size: (width, height),
        fps,
        inputs,
        output,
    } = Cli::parse().command;
    let mut metadata = BTreeMap::new();
    for i in inputs {
        let (name, desc) = i.split_once('=').context("expected NAME=WxH[@SAR]")?;
        let (dims, sar) = desc.split_once('@').unwrap_or((desc, "1/1"));
        let (width, height) = size(dims)?;
        ensure!(width > 0 && height > 0, "invalid video dimensions");
        let (sar_num, sar_den) = rate(sar)?;
        ensure!(
            metadata
                .insert(
                    name.to_owned(),
                    Source {
                        width,
                        height,
                        sar_num,
                        sar_den
                    }
                )
                .is_none(),
            "duplicate metadata for {name}"
        );
    }
    let input: Box<dyn Read> = if scene == Path::new("-") {
        Box::new(io::stdin())
    } else {
        Box::new(fs::File::open(&scene).with_context(|| scene.display().to_string())?)
    };
    let mut source = String::new();
    input
        .take(liblayout::abi::MAX_DOC_BYTES as u64 + 1)
        .read_to_string(&mut source)?;
    let compiler = Compiler::parse(&source, Canvas { width, height, fps })?;
    let out = compiler.compile(&metadata)?;
    eprintln!(
        "canvas={width}x{height} fps={}/{} layout_passes={}",
        fps.0, fps.1, out.layout_passes
    );
    for (i, name) in compiler
        .inputs()
        .iter()
        .take(compiler.video_count())
        .enumerate()
    {
        eprintln!("input[{i}] {name}");
    }
    let mut data = serde_json::to_vec_pretty(&out.scene)?;
    data.push(b'\n');
    if let Some(path) = output {
        ensure!(
            path.canonicalize()
                .ok()
                .is_none_or(|p| Some(p) != scene.canonicalize().ok()),
            "refusing to replace input scene"
        );
        for (j, asset) in out.assets.iter().enumerate() {
            let i = compiler.video_count() + j;
            let png = asset.png()?;
            let target = path.with_extension(format!("text{j}.png"));
            ensure!(
                target != path && target != scene,
                "text asset path collision"
            );
            atomic_write(&target, &png, false)?;
            eprintln!(
                "input[{i}] {} {}x{} {}",
                compiler.inputs()[i],
                asset.width,
                asset.height,
                target.display()
            );
        }
        atomic_write(&path, &data, true)?;
    } else {
        ensure!(
            out.assets.is_empty(),
            "use -o scene.json to save text assets"
        );
        io::stdout().write_all(&data)?;
    }
    Ok(())
}
