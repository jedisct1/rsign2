use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use minisign::{PublicKey, SecretKeyBox};

const MISMATCH: &str = "This is an Ed25519 signature, but the public key is an SLH-DSA key\n";

fn setup(name: &str) -> PathBuf {
    let mut i = 0;
    let dir = loop {
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("{}-{}", name, i));
        match fs::create_dir(&dir) {
            Ok(()) => break dir,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => i += 1,
            Err(e) => panic!("can't create {}: {}", dir.display(), e),
        }
    };
    fs::create_dir(dir.join("cfg")).unwrap();
    fs::write(dir.join("data"), "hello\n").unwrap();
    dir
}

fn rsign(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_rsign"))
        .args(args)
        .current_dir(dir)
        .env("RSIGN_CONFIG_DIR", dir.join("cfg"))
        .output()
        .unwrap()
}

fn succeeds(dir: &Path, args: &[&str]) -> String {
    let output = rsign(dir, args);
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(
        output.status.success(),
        "rsign {:?} failed: {}",
        args,
        stderr
    );
    stderr
}

fn fails(dir: &Path, args: &[&str]) -> String {
    let output = rsign(dir, args);
    assert!(!output.status.success(), "rsign {:?} succeeded", args);
    String::from_utf8(output.stderr).unwrap()
}

fn generate_both(dir: &Path) {
    succeeds(dir, &["generate", "--unencrypted"]);
    succeeds(dir, &["generate", "-E", "--unencrypted"]);
}

#[test]
fn side_by_side_keys() {
    let dir = setup("side_by_side_keys");
    succeeds(&dir, &["generate", "-W"]);
    succeeds(&dir, &["generate", "-E", "-W"]);
    // -W keys are still encrypted, just with an empty password.
    for name in ["cfg/rsign2.key", "cfg/rsign.key"] {
        let sk_box = SecretKeyBox::from(fs::read_to_string(dir.join(name)).unwrap());
        assert!(
            sk_box.into_unencrypted_secret_key().is_err(),
            "{} isn't encrypted",
            name
        );
    }
    succeeds(&dir, &["sign", "-W", "-t", "slh", "data"]);
    succeeds(&dir, &["sign", "-E", "-W", "-t", "ed", "data"]);
    let out = succeeds(&dir, &["verify", "data"]);
    assert!(out.contains("Trusted comment: slh\n"), "{}", out);
    let out = succeeds(&dir, &["verify", "-p", "rsign.pub", "data"]);
    assert!(out.contains("Trusted comment: ed\n"), "{}", out);
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn ed25519_keys_alone_still_work() {
    let dir = setup("ed25519_keys_alone_still_work");
    succeeds(&dir, &["generate", "-E", "--unencrypted"]);
    succeeds(&dir, &["sign", "data"]);
    succeeds(&dir, &["verify", "data"]);

    #[cfg(unix)]
    {
        // A broken link to an SLH-DSA key gets reported, not skipped.
        std::os::unix::fs::symlink("nowhere", dir.join("cfg/rsign2.key")).unwrap();
        std::os::unix::fs::symlink("nowhere", dir.join("rsign2.pub")).unwrap();
        let err = fails(&dir, &["sign", "data"]);
        assert!(err.contains("rsign2.key"), "{}", err);
        fails(&dir, &["verify", "data"]);
    }
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn suffix_follows_explicit_keys() {
    let dir = setup("suffix_follows_explicit_keys");
    generate_both(&dir);
    succeeds(&dir, &["sign", "-s", "cfg/rsign.key", "data"]);
    assert!(dir.join("data.minisig").exists());
    let pk = PublicKey::from_file(dir.join("rsign.pub"))
        .unwrap()
        .to_base64();
    succeeds(&dir, &["verify", "-P", &pk, "data"]);
    succeeds(
        &dir,
        &["sign", "-s", "cfg/rsign.key", "-x", "custom.sig", "data"],
    );
    succeeds(
        &dir,
        &["verify", "-p", "rsign.pub", "-x", "custom.sig", "data"],
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn ed25519_flag_rejections() {
    let dir = setup("ed25519_flag_rejections");
    succeeds(&dir, &["generate", "--unencrypted"]);
    let err = fails(&dir, &["sign", "-E", "-s", "cfg/rsign2.key", "data"]);
    assert!(err.contains("cannot be used with"), "{}", err);
    let sk_path = dir.join("cfg").join("rsign.key");
    let err = fails(&dir, &["sign", "-E", "data"]);
    assert_eq!(
        err,
        format!(
            "can't find secret key file at {}, try using -s instead of -E\n",
            sk_path.display()
        )
    );
    fs::copy(dir.join("cfg/rsign2.key"), &sk_path).unwrap();
    let err = fails(&dir, &["sign", "-E", "data"]);
    assert_eq!(
        err,
        format!(
            "-E needs an Ed25519 key, but {} is an SLH-DSA key\n",
            sk_path.display()
        )
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn verify_hints() {
    let dir = setup("verify_hints");
    generate_both(&dir);
    succeeds(&dir, &["sign", "-E", "data"]);

    let err = fails(&dir, &["verify", "data"]);
    assert!(
        err.starts_with(
            "To verify data's Ed25519 signature, add -p rsign.pub\n\
             could not read signature file data.minisig2"
        ),
        "{}",
        err
    );
    let err = fails(&dir, &["verify", "-q", "data"]);
    assert!(
        err.starts_with("could not read signature file data.minisig2"),
        "{}",
        err
    );

    let err = fails(&dir, &["verify", "-x", "data.minisig", "data"]);
    assert_eq!(err, format!("{MISMATCH}Try again with -p rsign.pub\n"));
    let err = fails(
        &dir,
        &["verify", "-p", "rsign2.pub", "-x", "data.minisig", "data"],
    );
    assert_eq!(err, MISMATCH);

    fs::copy(dir.join("data.minisig"), dir.join("data.minisig2")).unwrap();
    let err = fails(&dir, &["verify", "data"]);
    assert_eq!(err, MISMATCH);
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn failed_sign_leaves_signature_file_alone() {
    let dir = setup("failed_sign_leaves_signature_file_alone");
    generate_both(&dir);
    fs::write(dir.join("keep.sig"), "keep").unwrap();
    let err = fails(&dir, &["sign", "-p", "rsign.pub", "-x", "keep.sig", "data"]);
    assert!(
        err.contains("Could not verify signature with the provided public key ID"),
        "{}",
        err
    );
    assert_eq!(fs::read_to_string(dir.join("keep.sig")).unwrap(), "keep");
    fs::remove_dir_all(&dir).unwrap();
}
