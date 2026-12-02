mod fixtures;

use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

use anyhow::{Context, Result, bail, ensure};

fn main() -> Result<()> {
    let options: Vec<_> = env::args().skip(1).collect();
    let Some((task, args)) = options.split_first() else {
        println!("cargo xtask <dev|ui|build|check|test|deploy>");
        return Ok(());
    };
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .context("workspace root")?;
    env::set_current_dir(root)?;
    match task.as_str() {
        "dev" => {
            if !args.iter().any(|arg| arg == "--no-build") {
                build(root)?;
            }
            let mut command = wrangler(root);
            command.args(["dev", "--local", "--ip", "127.0.0.1", "--port", "8787"]);
            command.args(args.iter().filter(|arg| *arg != "--no-build"));
            run(&mut command)
        }
        "ui" => {
            let desktop = args.iter().any(|arg| arg == "--desktop");
            let mut command = dx(root)?;
            command.current_dir(root.join("apps/gallery")).arg("serve");
            if desktop {
                command.args([
                    "--platform",
                    "desktop",
                    "--no-default-features",
                    "--features",
                    "desktop",
                ]);
            } else {
                command.args(["--platform", "web", "--port", "3001"]);
            }
            command.args(args.iter().filter(|arg| *arg != "--desktop"));
            run(&mut command)
        }
        "build" => build(root),
        "check" => check(),
        "test" => {
            run(Command::new("cargo").args(["test", "--workspace", "--locked"]))?;
            if args.iter().any(|arg| arg == "--browser") {
                build(root)?;
                let capture = args.iter().any(|arg| arg == "--capture");
                let mut browser = Command::new("node");
                browser.arg("tests/e2e.mjs");
                if capture {
                    browser.arg("--capture");
                }
                run(&mut browser)?;
                run(dx(root)?.current_dir(root.join("apps/gallery")).args([
                    "build",
                    "--platform",
                    "web",
                    "--release",
                    "--locked",
                ]))?;
                let mut gallery = Command::new("node");
                gallery.arg("tests/gallery.mjs");
                if capture {
                    gallery.arg("--capture");
                }
                run(&mut gallery)?;
            }
            Ok(())
        }
        "deploy" => {
            build(root)?;
            run(wrangler(root).arg("deploy").args(args))
        }
        "fixture" => fixtures::generate(args),
        "manifest" => fixtures::read_snapshot(args),
        _ => bail!("Unknown xtask command {task}"),
    }
}

fn run(command: &mut Command) -> Result<()> {
    let status = command
        .status()
        .with_context(|| format!("could not run {:?}", command.get_program()))?;
    ensure!(
        status.success(),
        "{:?} exited with {status}",
        command.get_program()
    );
    Ok(())
}

fn local_bin(root: &Path, name: &str) -> PathBuf {
    let executable = if cfg!(windows) {
        format!("{name}.cmd")
    } else {
        name.to_owned()
    };
    root.join("node_modules").join(".bin").join(executable)
}

fn wrangler(root: &Path) -> Command {
    Command::new(local_bin(root, "wrangler"))
}

fn dx(root: &Path) -> Result<Command> {
    let version = Command::new("dx")
        .arg("--version")
        .output()
        .context("install Dioxus CLI 0.7.10")?;
    ensure!(
        version.status.success()
            && String::from_utf8_lossy(&version.stdout)
                .split_whitespace()
                .nth(1)
                == Some("0.7.10"),
        "Dioxus CLI 0.7.10 is required"
    );
    let local = root.join("node_modules/.bin");
    ensure!(
        local_bin(root, "esbuild").is_file() && local_bin(root, "wasm-opt").is_file(),
        "Install the pinned build tools with npm ci"
    );
    let search_path = env::var_os("PATH").unwrap_or_default();
    let path = env::join_paths(std::iter::once(local).chain(env::split_paths(&search_path)))?;
    let mut command = Command::new("dx");
    command
        .env("PATH", path)
        .env("NO_DOWNLOADS", "1")
        .env("RUSTUP_AUTO_INSTALL", "0");
    Ok(command)
}

fn build(root: &Path) -> Result<()> {
    run(dx(root)?.current_dir(root.join("apps/web")).args([
        "build",
        "--platform",
        "web",
        "--release",
        "--locked",
    ]))?;
    let web = root.join("dist/web");
    if web.exists() {
        fs::remove_dir_all(&web).context("remove the previous generated Web bundle")?;
    }
    copy_directory(&root.join("target/dx/nuvora-web/release/web/public"), &web)?;
    fs::write(web.join("studio.css"), nuvora_studio::stylesheet())?;
    fs::write(web.join("studio-init.js"), nuvora_studio::STARTUP)?;
    run(Command::new("worker-build")
        .current_dir(root.join("crates/worker"))
        .args([
            "--release",
            "--no-opt",
            "--out-dir",
            "../../dist/edge",
            "--",
            "--locked",
        ]))?;
    Ok(())
}

fn copy_directory(from: &Path, to: &Path) -> Result<()> {
    fs::create_dir_all(to)?;
    for child in fs::read_dir(from).with_context(|| format!("read {}", from.display()))? {
        let child = child?;
        let target = to.join(child.file_name());
        if child.file_type()?.is_dir() {
            copy_directory(&child.path(), &target)?;
        } else {
            fs::copy(child.path(), target)?;
        }
    }
    Ok(())
}

fn check() -> Result<()> {
    run(Command::new("cargo").args(["fmt", "--all", "--", "--check"]))?;
    run(Command::new("cargo").args([
        "clippy",
        "--workspace",
        "--all-targets",
        "--locked",
        "--",
        "-D",
        "warnings",
    ]))?;
    for package in ["nuvora-worker", "nuvora-web", "nuvora-gallery"] {
        run(Command::new("cargo").args([
            "clippy",
            "-p",
            package,
            "--target",
            "wasm32-unknown-unknown",
            "--locked",
            "--",
            "-D",
            "warnings",
        ]))?;
    }
    Ok(())
}
