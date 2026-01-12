use anyhow::Result;

#[cfg(target_os = "redox")]
fn main() -> Result<()> {
    use std::env;
    use std::io::{stdout, Write};
    use anyhow::{bail, Context};

    const MAN_PAGE: &'static str = /* @MANSTART{kill} */ r#"
    NAME
        kill - send a signal

    SYNOPSIS
        kill [ -h | --help ] [-SIGNAL | -s SIGNAL] PID...

    DESCRIPTION
        The kill utility sends a signal to a process. Multiple PIDs can be passed.
        Default signal is SIGTERM (15).

    OPTIONS
        --help, -h
            print this message
        -SIGNAL
            signal number (e.g., -9 for SIGKILL)
        -s SIGNAL
            signal number or name
    "#; /* @MANEND */

    let stdout = stdout();
    let mut stdout = stdout.lock();

    let args: Vec<String> = env::args().skip(1).collect();

    if args.iter().any(|a| a == "-h" || a == "--help") {
        stdout.write_all(MAN_PAGE.as_bytes())?;
        stdout.flush()?;
        return Ok(());
    }

    let mut sig: u32 = 15; // Default SIGTERM
    let mut pids: Vec<usize> = Vec::new();
    let mut i = 0;

    while i < args.len() {
        let arg = &args[i];
        if arg == "-s" {
            i += 1;
            if i >= args.len() {
                bail!("-s requires a signal argument");
            }
            sig = parse_signal(&args[i])?;
        } else if arg.starts_with('-') && arg.len() > 1 {
            // Handle -9, -KILL, etc.
            sig = parse_signal(&arg[1..])?;
        } else {
            // It's a PID
            let pid = arg.parse::<usize>().context("Failed to parse PID")?;
            pids.push(pid);
        }
        i += 1;
    }

    if pids.is_empty() {
        bail!("No PIDs specified. Use --help to see the usage.");
    }

    for pid in pids {
        libredox::call::kill(pid, sig)?;
    }
    Ok(())
}

#[cfg(target_os = "redox")]
fn parse_signal(s: &str) -> anyhow::Result<u32> {
    use anyhow::bail;

    // Try numeric first
    if let Ok(n) = s.parse::<u32>() {
        if n > 0x7F {
            bail!("Signal {} greater than 127", n);
        }
        return Ok(n);
    }

    // Handle signal names
    let sig = match s.to_uppercase().trim_start_matches("SIG") {
        "HUP" => 1,
        "INT" => 2,
        "QUIT" => 3,
        "ILL" => 4,
        "TRAP" => 5,
        "ABRT" | "IOT" => 6,
        "BUS" => 7,
        "FPE" => 8,
        "KILL" => 9,
        "USR1" => 10,
        "SEGV" => 11,
        "USR2" => 12,
        "PIPE" => 13,
        "ALRM" => 14,
        "TERM" => 15,
        "STKFLT" => 16,
        "CHLD" => 17,
        "CONT" => 18,
        "STOP" => 19,
        "TSTP" => 20,
        "TTIN" => 21,
        "TTOU" => 22,
        "URG" => 23,
        "XCPU" => 24,
        "XFSZ" => 25,
        "VTALRM" => 26,
        "PROF" => 27,
        "WINCH" => 28,
        "IO" | "POLL" => 29,
        "PWR" => 30,
        "SYS" => 31,
        _ => bail!("Unknown signal: {}", s),
    };
    Ok(sig)
}

#[cfg(not(target_os = "redox"))]
fn main() -> Result<()> {
    Err(anyhow::anyhow!("error: unimplemented outside redox"))
}
