#!/usr/bin/env python3
"""Apply the BaoBAB development diagnostics overlay to the pinned Xous console.

This overlay is source-controlled in BaoBAB and is only valid for the pinned
Xous Core revision documented by the parent build script. It is idempotent
and refuses unexpected local modifications.
"""
from pathlib import Path
import shutil
import subprocess
import sys

EXPECTED_REV = "ce9a96e16c18aaff69a3a17635c177c3e4026df6"
MARKER = "// BAOBAB_CONSOLE_OVERLAY_V1"

HERE = Path(__file__).resolve().parent
XOUS = Path(sys.argv[1]).resolve()
CONSOLE = XOUS / "apps-dabao/dabao-console"
CMDS = CONSOLE / "src/cmds.rs"
MAIN = CONSOLE / "src/main.rs"
SHELL = CONSOLE / "src/shell.rs"
MANIFEST = CONSOLE / "Cargo.toml"

OVERLAY_FILES = [
    ("cmds/app.rs", "src/cmds/app.rs"),
    ("cmds/epaper.rs", "src/cmds/epaper.rs"),
    ("cmds/buttons.rs", "src/cmds/buttons.rs"),
    ("../../services/system/input/buttons.rs", "src/cmds/buttons/driver.rs"),
    ("../../api/system/src/protocol.rs", "src/cmds/buttons/protocol.rs"),
    ("cmds/haptic.rs", "src/cmds/haptic.rs"),
    ("../../drivers/haptic/drv2605l.rs", "src/cmds/haptic_api.rs"),
]

# The only supported in-place upgrade is the immediately previous
# BaoBAB-managed buttons command. The blob hash is checked before replacement,
# so unrelated local edits in the pinned Xous checkout are never overwritten.
UPGRADEABLE_OVERLAY_BLOBS = {
    # Previous canonical protocol from BaoBaB commit 8c547a0.
    "src/cmds/buttons/protocol.rs": {"ff942a487814d2ccc0b0d6b7accec9b87df6f466"},
    "src/cmds/buttons/driver.rs": {"51ef8b631a2a932a5968e4dac5b9abe8b94e83b7"},
    "src/cmds/buttons.rs": {"59482419340018a6dd992efe6de7701a2c7ae1ab", "70da54c3617783475bd1786750aebef8229f28c0", "f00b8fbd1f82e7507207bde59dc4709f7c85a97a"},
    "src/cmds/app.rs": {"20fd221a015a861715c7b6b139bf01e3a1d9f26a", "65bb41252c93635ca4ccd8c6d2f84b030ed42eea", "db6ff012e186d355dd16530bdb859a72706f0157", "2c765d3144e3564b1978b10dfade3241c399a336", "a5b8a229c50e863a5f775defeac9418054024e12", "a281902d7c9abeb908e78b0246de8f42d4c9ee04", "f2f06a8afc43b11c10c53433528ee6572b61311e", "f31073196233994601e1b9214f029b0e96a12cfb"},
}

EXPECTED_STATUS = {
    "libs/bao1x-hal/src/usb/driver.rs",
    "apps-dabao/dabao-console/src/cmds.rs",
    "apps-dabao/dabao-console/src/main.rs",
    "apps-dabao/dabao-console/src/shell.rs",
    "apps-dabao/dabao-console/Cargo.toml",
    "libs/bao1x-hal/src/usb/driver.rs",
    "libs/bao1x-hal/src/usb/driver.rs",
    "apps-dabao/dabao-console/src/cmds/app.rs",
    "apps-dabao/dabao-console/src/cmds/epaper.rs",
    "apps-dabao/dabao-console/src/cmds/buttons.rs",
    "apps-dabao/dabao-console/src/cmds/buttons/driver.rs",
    "apps-dabao/dabao-console/src/cmds/buttons/protocol.rs",
    "apps-dabao/dabao-console/src/cmds/haptic.rs",
    "apps-dabao/dabao-console/src/cmds/haptic_api.rs",
}


def git(*args):
    return subprocess.check_output(["git", "-C", str(XOUS), *args], text=True).strip()


def verify_status(allow_missing_protocol=False):
    lines = git("status", "--porcelain", "--untracked-files=all").splitlines()
    actual = set()
    for line in lines:
        # Porcelain v1 has two status columns followed by a separator;
        # strip from column 2 so staged/unstaged states are handled uniformly.
        path = line[2:].lstrip()
        if " -> " in path:
            path = path.split(" -> ", 1)[1]
        actual.add(path)
    unexpected = actual - EXPECTED_STATUS
    missing = EXPECTED_STATUS - actual
    if allow_missing_protocol:
        missing.discard("apps-dabao/dabao-console/src/cmds/buttons/protocol.rs")
    if unexpected or missing:
        raise SystemExit(
            "Xous checkout has unexpected overlay state.\n"
            f"Unexpected: {sorted(unexpected)}\nMissing: {sorted(missing)}\n"
            "Do not clean or overwrite this checkout; inspect it first."
        )


def verify_overlay():
    if MARKER not in CMDS.read_text():
        raise SystemExit("Console overlay marker is missing.")
    if "BAOBAB_CONSOLE_BOOT" not in MAIN.read_text():
        raise SystemExit("Console boot logging marker is missing.")
    if 'log::trace!("{:?}", console_op);' not in SHELL.read_text():
        raise SystemExit("Per-keypress console logging is not downgraded to Trace.")
    manifest = MANIFEST.read_text()
    if 'debug-boot = []' not in manifest:
        raise SystemExit("Console debug-boot feature is missing.")
    if 'default = ["extra-cmds", "bio-math-test", "bio-wheel-test", "debug-boot"]' not in manifest:
        raise SystemExit("Console debug-boot feature is not enabled for development builds.")
    for source, target in OVERLAY_FILES:
        expected = (HERE / source).read_bytes()
        actual = (CONSOLE / target).read_bytes()
        if actual != expected:
            raise SystemExit(f"Overlay file differs from BaoBAB source: {target}")
    verify_status()
    subprocess.check_call([sys.executable, str(HERE.parent / "xous-usb-baseline/apply.py"), str(XOUS), "--verify"])
    print("BaoBAB console overlay and USB baseline already applied and verified.")


def apply_overlay():
    usb_patch = HERE.parent / "xous-usb-baseline/apply.py"
    subprocess.check_call([sys.executable, str(usb_patch), str(XOUS)])
    revision = git("rev-parse", "HEAD")
    if revision != EXPECTED_REV:
        raise SystemExit(f"Wrong Xous revision {revision}; expected {EXPECTED_REV}")

    if MARKER in CMDS.read_text():
        # Existing overlay installations are upgradeable only when the Xous
        # worktree contains exactly the expected BaoBAB-managed paths.
        # Unknown changes are preserved and cause a hard stop.
        verify_status(allow_missing_protocol=True)

        manifest = MANIFEST.read_text()
        old_default = 'default = []'
        new_default = 'default = ["extra-cmds", "bio-math-test", "bio-wheel-test", "debug-boot"]'
        if old_default in manifest:
            MANIFEST.write_text(manifest.replace(old_default, new_default, 1))

        shell = SHELL.read_text()
        old_keylog = '        log::debug!("{:?}", console_op);'
        new_keylog = '        log::trace!("{:?}", console_op);'
        if old_keylog in shell:
            SHELL.write_text(shell.replace(old_keylog, new_keylog, 1))

        for source, target in OVERLAY_FILES:
            expected = (HERE / source).read_bytes()
            destination = CONSOLE / target
            actual = destination.read_bytes() if destination.exists() else b""
            if actual == expected:
                continue
            relative_target = str(Path("apps-dabao/dabao-console") / target)
            previous_blob = git("hash-object", relative_target) if destination.exists() else ""
            if target == "src/cmds/buttons/protocol.rs" and not destination.exists():
                destination.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(HERE / source, destination)
                print(f"Installed BaoBAB overlay file: {target}")
                continue
            if previous_blob not in UPGRADEABLE_OVERLAY_BLOBS.get(target, set()):
                raise SystemExit(
                    f"Refusing to overwrite unexpected overlay file: {target} "
                    f"(blob {previous_blob or 'missing'}). Preserve and inspect it first."
                )
            shutil.copyfile(HERE / source, destination)
            print(f"Upgraded BaoBAB overlay file: {target}")

        verify_overlay()
        return

    status = git("status", "--porcelain", "--untracked-files=all")
    if status.strip() != 'M libs/bao1x-hal/src/usb/driver.rs':
        raise SystemExit(
            "Refusing to apply the BaoBAB console overlay to a dirty Xous checkout.\n"
            + status
        )

    for source, target in OVERLAY_FILES:
        destination = CONSOLE / target
        destination.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(HERE / source, destination)

    cmds = CMDS.read_text()
    anchors = [
        "mod touch;\nuse touch::*;\n",
        "    touch_cmd: Touch,\n",
        "            touch_cmd: Touch::new(),\n",
        "            &mut self.touch_cmd,\n",
    ]
    if any(anchor not in cmds for anchor in anchors):
        raise SystemExit("Pinned cmds.rs structure differs from expected upstream source.")

    cmds = cmds.replace(
        anchors[0],
        anchors[0]
        + MARKER + "\n"
        + "mod app;\nuse app::*;\n"
        + "mod epaper;\nuse epaper::*;\n"
        + "mod buttons;\nuse buttons::*;\n"
        + "mod haptic;\nuse haptic::*;\n",
        1,
    )
    cmds = cmds.replace(
        anchors[1],
        anchors[1]
        + "    app_cmd: AppCmd,\n"
        + "    epaper_cmd: EpaperCmd,\n"
        + "    buttons_cmd: ButtonsCmd,\n"
        + "    haptic_cmd: HapticCmd,\n",
        1,
    )
    cmds = cmds.replace(
        anchors[2],
        anchors[2]
        + "            app_cmd: AppCmd,\n"
        + "            epaper_cmd: EpaperCmd,\n"
        + "            buttons_cmd: ButtonsCmd,\n"
        + "            haptic_cmd: HapticCmd,\n",
        1,
    )
    cmds = cmds.replace(
        anchors[3],
        anchors[3]
        + "            &mut self.app_cmd,\n"
        + "            &mut self.epaper_cmd,\n"
        + "            &mut self.buttons_cmd,\n"
        + "            &mut self.haptic_cmd,\n",
        1,
    )
    CMDS.write_text(cmds)

    shell = SHELL.read_text()
    old_keylog = '        log::debug!("{:?}", console_op);'
    new_keylog = '        log::trace!("{:?}", console_op);'
    if old_keylog not in shell:
        raise SystemExit("Pinned shell.rs keypress logging anchor differs from expected upstream source.")
    SHELL.write_text(shell.replace(old_keylog, new_keylog, 1))

    main = MAIN.read_text()
    old = '    log::set_max_level(log::LevelFilter::Info);\n    log::info!("my PID is {}", xous::process::id());'
    new = (
        '    log::set_max_level(log::LevelFilter::Debug);\n'
        '    log::info!("[BAOBAB_CONSOLE_BOOT 00] console starting; PID {}", xous::process::id());'
    )
    if old not in main:
        raise SystemExit("Pinned console main.rs startup block differs from expected source.")
    main = main.replace(old, new, 1)
    main = main.replace(
        "    let hal = bao1x_hal_service::Hal::new();",
        '    log::debug!("[BAOBAB_CONSOLE_BOOT 01] connecting to Baochip HAL");\n'
        "    let hal = bao1x_hal_service::Hal::new();\n"
        '    log::debug!("[BAOBAB_CONSOLE_BOOT 02] HAL connected");',
        1,
    )
    main = main.replace(
        "    hal.set_preemption(true);",
        "    hal.set_preemption(true);\n"
        '    log::debug!("[BAOBAB_CONSOLE_BOOT 03] preemption enabled");',
        1,
    )
    main = main.replace(
        "    shell::start_shell();",
        "    shell::start_shell();\n"
        '    log::info!("[BAOBAB_CONSOLE_BOOT 04] command shell started");',
        1,
    )
    main = main.replace(
        "    usb.serial_console_input_injection();",
        "    usb.serial_console_input_injection();\n"
        '    log::info!("[BAOBAB_CONSOLE_BOOT 05] USB serial input injection active");',
        1,
    )
    main = main.replace(
        "    // This idiom creates a dummy server that blocks. This effectively parks the parent",
        '    log::info!("[BAOBAB_CONSOLE_BOOT 06] console ready");\n'
        "    // This idiom creates a dummy server that blocks. This effectively parks the parent",
        1,
    )
    main = main.replace(
        '    log::set_max_level(log::LevelFilter::Debug);',
        '    #[cfg(feature = "debug-boot")]\n    log::set_max_level(log::LevelFilter::Debug);\n'
        '    #[cfg(not(feature = "debug-boot"))]\n'
        '    log::set_max_level(log::LevelFilter::Info);',
        1,
    )
    main = "// BAOBAB_CONSOLE_BOOT_V1\n" + main
    MAIN.write_text(main)

    manifest = MANIFEST.read_text()
    default_line = 'default = []'
    if default_line not in manifest:
        raise SystemExit("Pinned console Cargo.toml feature table differs from expected upstream source.")
    manifest = manifest.replace(
        default_line,
        'default = ["extra-cmds", "bio-math-test", "bio-wheel-test", "debug-boot"]\ndebug-boot = []',
        1,
    )
    MANIFEST.write_text(manifest)

    verify_overlay()
    print("Applied BaoBAB console diagnostics overlay.")


if __name__ == "__main__":
    if len(sys.argv) != 2:
        raise SystemExit("usage: apply.py /path/to/xous-core-ce9a96e")
    apply_overlay()
