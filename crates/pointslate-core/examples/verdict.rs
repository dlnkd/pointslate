//! For `tools/compare_checkers.py`: reads files from standard input, each after its length in 4 bytes (big-endian), and
//! prints the result for each: the reason why it isn't a panel, or `ok` and then the panel as PointSlate writes it, in
//! hexadecimal digits.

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
        match Profile::from_json(&file) {
            Ok(panel) => {
                let written: String = panel.to_json().bytes().map(|byte| format!("{byte:02x}")).collect();
                writeln!(output, "ok:{written}")?;
            }
            Err(refusal) => writeln!(output, "{}", refusal.reason.code())?,
        }
    }
}
