use crate::{parse, DocumentEvent, Position, SxmlError, Token};
use std::fmt::{self, Write};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Failure to read, compile, or write a generated SXML document.
#[derive(Debug)]
pub enum CompileError {
    Io { path: PathBuf, error: io::Error },
    Sxml(SxmlError),
}

impl fmt::Display for CompileError {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, error } => write!(output, "{}: {error}", path.display()),
            Self::Sxml(error) => error.fmt(output),
        }
    }
}

impl std::error::Error for CompileError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io { error, .. } => Some(error),
            Self::Sxml(error) => Some(error),
        }
    }
}

/// Compile a UTF-8 SXML file into a Rust expression for `include!`.
///
/// Call this from `build.rs` with an output path inside Cargo's `OUT_DIR`.
/// The function tells Cargo to rerun when the input file changes. The resulting
/// expression requires `slate_ui` in scope and produces a
/// `slate_ui::sxml::CompiledDocument`. Component and model checks use the
/// consumer's registry and view model when the document is constructed.
pub fn compile(input: impl AsRef<Path>, output: impl AsRef<Path>) -> Result<(), CompileError> {
    let input = input.as_ref();
    let output = output.as_ref();
    println!("cargo:rerun-if-changed={}", input.display());
    let xml = fs::read_to_string(input).map_err(|error| CompileError::Io {
        path: input.into(),
        error,
    })?;
    let source_name = input.to_string_lossy();
    let generated = generate(&source_name, &xml).map_err(CompileError::Sxml)?;
    fs::write(output, generated).map_err(|error| CompileError::Io {
        path: output.into(),
        error,
    })
}

fn generate(source_name: &str, xml: &str) -> Result<String, SxmlError> {
    let xml = xml.strip_prefix('\u{feff}').unwrap_or(xml);
    let mut line_starts = vec![0];
    for (index, byte) in xml.bytes().enumerate() {
        if byte == b'\n' || (byte == b'\r' && xml.as_bytes().get(index + 1) != Some(&b'\n')) {
            line_starts.push(index + 1);
        }
    }
    let located = |token: &Token| {
        let Position::Offset(offset) = token.position else {
            unreachable!("the XML parser emits byte offsets")
        };
        let line = line_starts.partition_point(|&start| start <= offset);
        let column = xml[line_starts[line - 1]..offset].chars().count() + 1;
        format!("({:?}, {line}, {column})", token.spelling)
    };

    let mut rust = String::from(
        "{\n    use slate_ui::sxml::{CompiledDocument, compiled::{Instruction, Attribute}};\n",
    );
    writeln!(rust, "    CompiledDocument::new({source_name:?}, &[").unwrap();
    parse(xml, |event| {
        match event {
            DocumentEvent::Start(token, name, properties) => {
                writeln!(
                    rust,
                    "        Instruction::Start({}, {:?}, {:?}, &[",
                    located(&token),
                    name.namespace,
                    name.local,
                )
                .unwrap();
                for property in properties {
                    writeln!(
                        rust,
                        "            Attribute({}, {:?}, {:?}, {:?}),",
                        located(&property.token),
                        property.name.namespace,
                        property.name.local,
                        property.value,
                    )
                    .unwrap();
                }
                rust.push_str("        ]),\n");
            }
            DocumentEvent::Text(token, value) => {
                writeln!(
                    rust,
                    "        Instruction::Text({}, {value:?}),",
                    located(&token)
                )
                .unwrap();
            }
            DocumentEvent::End => rust.push_str("        Instruction::End,\n"),
        }
        Ok(())
    })
    .map_err(|error| error.in_source(source_name, xml))?;
    rust.push_str("    ])\n}\n");
    Ok(rust)
}
