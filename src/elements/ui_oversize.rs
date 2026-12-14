use std::io::{self, Write};

use crossterm::{execute, terminal::SetSize};

use crate::route::Transition;

pub fn detect<W: Write>(stdout: &mut W) -> io::Result<Option<Transition>> {
    execute!(stdout, SetSize(80, 43))?;
    Ok(None)
}
