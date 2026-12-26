//! Checks signatures with OpenSSH's `ssh-keygen`. The one thing here that isn't
//! our own: a homemade signature could pass every test and still be forgeable.
use std::io::Write;
use std::os::unix::fs::DirBuilderExt;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};

/// Keeps a signature made for Lunna 0 from counting anywhere else, and the reverse.
pub const PURPOSE: &str = "lunna0";

/// Fixed places, since anyone who sets PATH could offer a tool that says yes.
const TOOLS: [&str; 2] = ["/usr/bin/ssh-keygen", "/run/current-system/sw/bin/ssh-keygen"];

/// `TYPE BASE64`, as in a `.pub` file but for the comment. Anything else is
/// refused, because options in front of a key can change what it may sign.
pub fn public_key(text: &str) -> Option<String> {
    let mut words = text.split_whitespace();
    let (kind, key) = (words.next()?, words.next()?);
    let known = [
        "ssh-ed25519",
        "sk-ssh-ed25519@openssh.com",
        "ecdsa-sha2-nistp256",
        "sk-ecdsa-sha2-nistp256@openssh.com",
        "ssh-rsa",
    ];
    let base64 = |c: char| c.is_ascii_alphanumeric() || "+/=".contains(c);
    (known.contains(&kind) && key.len() > 40 && key.chars().all(base64))
        .then(|| format!("{kind} {key}"))
}

/// Did the holder of `key` sign exactly this message? An `Err` means that it
/// could not be checked, which is neither yes nor no.
pub fn verify(key: &str, message: &str, signature: &str) -> Result<bool, String> {
    let Some(tool) = TOOLS.iter().find(|t| std::path::Path::new(t).exists()) else {
        return Err("this needs ssh-keygen: install OpenSSH (on Ubuntu, `apt install openssh-client`)".into());
    };
    static COUNT: AtomicU32 = AtomicU32::new(0);
    let n = COUNT.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("lunna0-{}-{n}", std::process::id()));
    // Fails if it exists, so nobody can have prepared it.
    std::fs::DirBuilder::new().mode(0o700).create(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let check = || -> std::io::Result<bool> {
        let (signers, sig) = (dir.join("signers"), dir.join("sig"));
        std::fs::write(&signers, format!("approver namespaces=\"{PURPOSE}\" {key}\n"))?;
        std::fs::write(&sig, signature)?;
        let mut child = Command::new(tool)
            .args(["-Y", "verify", "-I", "approver", "-n", PURPOSE, "-f"])
            .arg(&signers)
            .arg("-s")
            .arg(&sig)
            .env_clear()
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
        // It may stop reading early, when the signature is malformed.
        let _ = child.stdin.take().unwrap().write_all(message.as_bytes());
        Ok(child.wait()?.success())
    };
    let result = check().map_err(|e| format!("could not check the signature: {e}"));
    let _ = std::fs::remove_dir_all(&dir);
    result
}
