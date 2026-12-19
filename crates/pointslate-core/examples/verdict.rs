//! For `tools/compare_checkers.py`: reads files from standard input, each after its length in 4 bytes (big-endian), and
//! prints the result for each: `ok`, or the reason why it isn't a panel.

use std::io::{self, ErrorKind, Read, Write};

use pointslate_core::profile::Profile;

fn main() -> io::Result<()> {
    let mut input = io::stdin().lock();
    let mut output = io::BufWriter::new(io::stdout().lock());
    loop {
        let mut length = [0; 4];
        match input.read_exact(&mut length) {
            Err(error) if error.kind() == ErrorKind::UnexpectedEof => return output.flush(),
            result => result?,
        }
        let mut file = vec![0; u32::from_be_bytes(length) as usize];
        input.read_exact(&mut file)?;
        writeln!(output, "{}", Profile::from_json(&file).map_or_else(|refusal| refusal.reason.code(), |_| "ok"))?;
    }
}
