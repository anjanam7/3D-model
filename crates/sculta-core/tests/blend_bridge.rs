#![cfg(not(target_arch = "wasm32"))]

use sculta_core::export::write_blend_from_glb_bytes;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

static BLENDER_ENV_LOCK: Mutex<()> = Mutex::new(());

struct EnvVarGuard {
    key: &'static str,
    prev: Option<String>,
}

impl EnvVarGuard {
    fn set(key: &'static str, val: &Path) -> Self {
        let prev = std::env::var(key).ok();
        std::env::set_var(key, val);
        Self { key, prev }
    }
}

impl Drop for EnvVarGuard {
    fn drop(&mut self) {
        match &self.prev {
            Some(v) => std::env::set_var(self.key, v),
            None => std::env::remove_var(self.key),
        }
    }
}

struct TempDirGuard(PathBuf);

impl Drop for TempDirGuard {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn make_unique_temp_dir(label: &str) -> TempDirGuard {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let dir = std::env::temp_dir().join(format!(
        "sculta_{label}_{}_{}",
        std::process::id(),
        nanos
    ));
    fs::create_dir_all(&dir).expect("create test temp dir");
    TempDirGuard(dir)
}

fn write_mock_blender(
    dir: &Path,
    name: &str,
    log_path: &Path,
    captured_py: &Path,
    succeed: bool,
) -> PathBuf {
    #[cfg(windows)]
    {
        let script_path = dir.join(format!("{name}.cmd"));
        let exit_tail = if succeed {
            "copy /Y \"%IN_GLB%\" \"%OUT_BLEND%\" >nul\r\nexit /b 0\r\n"
        } else {
            "echo simulated blender failure 1>&2\r\nexit /b 7\r\n"
        };
        let body = format!(
            "@echo off\r\n\
             set \"PY_SCRIPT=%~4\"\r\n\
             set \"IN_GLB=%~6\"\r\n\
             set \"OUT_BLEND=%~7\"\r\n\
             type nul > \"{log}\"\r\n\
             :argloop\r\n\
             if \"%~1\"==\"\" goto argdone\r\n\
             >> \"{log}\" echo %~1\r\n\
             shift\r\n\
             goto argloop\r\n\
             :argdone\r\n\
             copy /Y \"%PY_SCRIPT%\" \"{cap}\" >nul\r\n\
             {exit_tail}",
            log = log_path.display(),
            cap = captured_py.display(),
            exit_tail = exit_tail,
        );
        fs::write(&script_path, body).expect("write mock .cmd blender script");
        script_path
    }
    #[cfg(not(windows))]
    {
        use std::os::unix::fs::PermissionsExt;
        let script_path = dir.join(format!("{name}.sh"));
        let exit_tail = if succeed {
            "cp \"$6\" \"$7\"\nexit 0\n"
        } else {
            "echo 'simulated blender failure' >&2\nexit 7\n"
        };
        let body = format!(
            "#!/bin/sh\n\
             : > '{log}'\n\
             for a in \"$@\"; do\n\
               printf '%s\\n' \"$a\" >> '{log}'\n\
             done\n\
             cp \"$4\" '{cap}'\n\
             {exit_tail}",
            log = log_path.display(),
            cap = captured_py.display(),
            exit_tail = exit_tail,
        );
        fs::write(&script_path, body).expect("write mock .sh blender script");
        let mut perms = fs::metadata(&script_path)
            .expect("stat mock .sh")
            .permissions();
        perms.set_mode(0o755);
        fs::set_permissions(&script_path, perms).expect("chmod mock .sh");
        script_path
    }
}

fn assert_bridge_argv_and_cleanup(args: &[String], expected_out: &Path, captured_py: &Path) {
    assert_eq!(args.len(), 7, "unexpected bridge argv: {args:?}");
    assert_eq!(args[0], "--background");
    assert_eq!(args[1], "--factory-startup");
    assert_eq!(args[2], "--python");
    assert!(
        !args.iter().any(|a| a.contains("--python-expr")),
        "bridge must never use --python-expr: {args:?}"
    );
    assert_eq!(args[4], "--");
    assert_eq!(Path::new(&args[6]), expected_out);

    let bridge_py_path = Path::new(&args[3]);
    let input_glb_path = Path::new(&args[5]);
    let bridge_dir = bridge_py_path
        .parent()
        .expect("bridge.py must live in private temp dir");
    assert_eq!(
        Some(bridge_dir),
        input_glb_path.parent(),
        "bridge.py and input.glb must share the private temp dir"
    );
    assert_eq!(
        bridge_py_path.file_name().and_then(|s| s.to_str()),
        Some("bridge.py")
    );
    assert_eq!(
        input_glb_path.file_name().and_then(|s| s.to_str()),
        Some("input.glb")
    );
    assert!(
        bridge_dir
            .file_name()
            .and_then(|s| s.to_str())
            .is_some_and(|n| n.starts_with("sculta_blend_bridge_")),
        "expected private sculta_blend_bridge_* dir, got {}",
        bridge_dir.display()
    );
    assert!(
        !bridge_dir.exists(),
        "private temp dir {} must be removed after bridge exits",
        bridge_dir.display()
    );

    let script_src = fs::read_to_string(captured_py).expect("read captured bridge.py");
    assert!(script_src.contains("sys.argv.index('--')"));
    assert!(
        !script_src.contains(&expected_out.display().to_string()),
        "bridge.py must read paths from sys.argv, not interpolate output paths"
    );
}

#[test]
fn blend_bridge_passes_safe_argv_handles_spaces_and_cleans_up_on_success_and_failure() {
    let _lock = BLENDER_ENV_LOCK.lock().expect("lock BLENDER_BIN");
    let sandbox = make_unique_temp_dir("blend_bridge_test");
    let glb_payload = b"glTF\x02\x00\x00\x00mock-glb-payload";

    // 1. Success path with spaces in both output parent directory and file name.
    let ok_log = sandbox.0.join("ok_args.log");
    let ok_py = sandbox.0.join("ok_bridge.py");
    let ok_mock = write_mock_blender(&sandbox.0, "mock_ok", &ok_log, &ok_py, true);
    let out_with_spaces = sandbox.0.join("out dir with spaces").join("my part.blend");

    {
        let _env = EnvVarGuard::set("BLENDER_BIN", &ok_mock);
        write_blend_from_glb_bytes(glb_payload, &out_with_spaces)
            .expect("mock blender success should succeed");
    }

    let ok_args: Vec<String> = fs::read_to_string(&ok_log)
        .expect("read ok arg log")
        .lines()
        .map(|s| s.trim_end_matches('\r').to_string())
        .collect();
    assert_bridge_argv_and_cleanup(&ok_args, &out_with_spaces, &ok_py);
    let written = fs::read(&out_with_spaces).expect("mock .blend file should exist");
    assert_eq!(written, glb_payload);

    // 2. Non-zero exit path must surface stderr/failure and still clean up the private temp dir.
    let fail_log = sandbox.0.join("fail_args.log");
    let fail_py = sandbox.0.join("fail_bridge.py");
    let fail_mock = write_mock_blender(&sandbox.0, "mock_fail", &fail_log, &fail_py, false);
    let fail_out = sandbox.0.join("fail dir").join("broken model.blend");

    let err = {
        let _env = EnvVarGuard::set("BLENDER_BIN", &fail_mock);
        write_blend_from_glb_bytes(glb_payload, &fail_out)
            .expect_err("mock blender exit 7 must return Err")
    };
    assert!(
        err.contains("Blender .blend export failed") && err.contains("simulated blender failure"),
        "unexpected error message: {err}"
    );
    let fail_args: Vec<String> = fs::read_to_string(&fail_log)
        .expect("read fail arg log")
        .lines()
        .map(|s| s.trim_end_matches('\r').to_string())
        .collect();
    assert_bridge_argv_and_cleanup(&fail_args, &fail_out, &fail_py);
}
