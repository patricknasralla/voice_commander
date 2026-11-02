use std::process::Stdio;

use anyhow::Result;
use tokio::io::AsyncReadExt;
use tokio::process::{Child, Command};
use tokio::task::JoinHandle;

pub const SAMPLE_RATE: i32 = 16_000;

/// PipeWire capture via `pw-record` (no dev headers needed): raw f32 LE mono 16 kHz on stdout.
pub struct Mic {
    child: Child,
    // Drains stdout while recording; the 64 KiB pipe buffer only holds ~1 s of audio.
    reader: JoinHandle<std::io::Result<Vec<u8>>>,
}

impl Mic {
    pub fn start() -> Result<Self> {
        let mut child = Command::new("pw-record")
            .arg("--raw").arg(format!("--rate={SAMPLE_RATE}"))
            .args(["--channels=1", "--format=f32", "--latency=20ms", "-"])
            .stdout(Stdio::piped())
            .kill_on_drop(true)
            .spawn()?;
        let mut stdout = child.stdout.take().unwrap();
        let reader = tokio::spawn(async move {
            let mut bytes = Vec::new();
            stdout.read_to_end(&mut bytes).await?;
            Ok(bytes)
        });
        Ok(Self { child, reader })
    }

    pub async fn stop(mut self) -> Result<Vec<f32>> {
        // SIGINT, not SIGKILL: lets pw-record flush its last buffer so the Utterance's tail isn't clipped.
        unsafe { kill(self.child.id().expect("pw-record running") as i32, 2) };
        self.child.wait().await?;
        let bytes = self.reader.await??;
        Ok(bytes
            .chunks_exact(4)
            .map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]))
            .collect())
    }
}

unsafe extern "C" {
    fn kill(pid: i32, sig: i32) -> i32;
}
