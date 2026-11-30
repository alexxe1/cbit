use serde::Serialize;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Error,
    Warning,
    Note,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Diagnostic {
    pub file: String,
    /// 1-based. 0 when the compiler gives no location (e.g. linker errors).
    pub line: u32,
    pub column: u32,
    pub severity: Severity,
    pub message: String,
    /// Index of the line in the compiler output, so the build log can link to it.
    pub output_line: usize,
}

/// Parses gcc/ld output (run with LC_ALL=C, so keywords are always in English).
/// Relative file paths are resolved against `base_dir`.
pub fn parse(output: &str, base_dir: &Path) -> Vec<Diagnostic> {
    output
        .lines()
        .enumerate()
        .filter_map(|(index, line)| {
            let mut d = parse_compiler_line(line).or_else(|| parse_linker_line(line))?;
            d.output_line = index;
            Some(d)
        })
        .map(|mut d| {
            if !d.file.is_empty() && Path::new(&d.file).is_relative() {
                d.file = base_dir.join(&d.file).to_string_lossy().into_owned();
            }
            d
        })
        .collect()
}

/// "path/main.c:7:27: error: expected ';' before 'return'"
fn parse_compiler_line(line: &str) -> Option<Diagnostic> {
    for (keyword, severity) in [
        (": fatal error: ", Severity::Error),
        (": error: ", Severity::Error),
        (": warning: ", Severity::Warning),
        (": note: ", Severity::Note),
    ] {
        let Some(index) = line.find(keyword) else {
            continue;
        };
        // None for lines like "collect2: error: ld returned 1 exit status".
        let (file, line_no, column) = split_location(&line[..index])?;
        return Some(Diagnostic {
            file: file.to_string(),
            line: line_no,
            column,
            severity,
            message: line[index + keyword.len()..].trim().to_string(),
            output_line: 0,
        });
    }
    None
}

/// "file:line:column" or "file:line". Splits from the right because Windows paths
/// contain a colon (C:\...).
fn split_location(location: &str) -> Option<(&str, u32, u32)> {
    let (rest, last) = location.rsplit_once(':')?;
    let last: u32 = last.parse().ok()?;
    if let Some((file, line)) = rest.rsplit_once(':') {
        if let Ok(line) = line.parse() {
            return Some((file, line, last));
        }
    }
    Some((rest, last, 1))
}

/// "main.c:(.text+0xe): undefined reference to `f'"
fn parse_linker_line(line: &str) -> Option<Diagnostic> {
    let index = line.find(": undefined reference to ")?;
    let file = line[..index].split(":(").next()?.to_string();
    Some(Diagnostic {
        file,
        line: 0,
        column: 0,
        severity: Severity::Error,
        message: line[index + 2..].trim().to_string(),
        output_line: 0,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const BASE: &str = "/home/ana/tp1";

    fn parse_one(line: &str) -> Diagnostic {
        let mut all = parse(line, Path::new(BASE));
        assert_eq!(all.len(), 1, "{line}");
        all.remove(0)
    }

    #[test]
    fn error_with_line_and_column() {
        let d = parse_one("/home/ana/tp1/main.c:7:27: error: expected ';' before 'return'");
        assert_eq!(d.file, "/home/ana/tp1/main.c");
        assert_eq!((d.line, d.column), (7, 27));
        assert_eq!(d.severity, Severity::Error);
        assert_eq!(d.message, "expected ';' before 'return'");
    }

    #[test]
    fn warning_and_note() {
        let warning = parse_one("main.c:6:9: warning: unused variable 'x' [-Wunused-variable]");
        assert_eq!(warning.severity, Severity::Warning);
        let note = parse_one("main.c:1:1: note: include '<stdio.h>' or provide a declaration");
        assert_eq!(note.severity, Severity::Note);
    }

    #[test]
    fn relative_paths_are_resolved() {
        let d = parse_one("lista.h:3:5: error: unknown type name 'Nodo'");
        assert_eq!(d.file, Path::new(BASE).join("lista.h").to_string_lossy());
    }

    #[test]
    fn windows_paths_keep_the_drive_colon() {
        assert_eq!(
            split_location(r"C:\Users\ana\tp1\main.c:10:5"),
            Some((r"C:\Users\ana\tp1\main.c", 10, 5))
        );
        assert_eq!(
            split_location(r"C:\Users\ana\tp1\main.c:2"),
            Some((r"C:\Users\ana\tp1\main.c", 2, 1))
        );
    }

    #[test]
    fn fatal_error_without_column() {
        let d = parse_one("main.c:2: fatal error: lista.h: No such file or directory");
        assert_eq!(d.severity, Severity::Error);
        assert_eq!((d.line, d.column), (2, 1));
    }

    #[test]
    fn linker_undefined_reference() {
        let d = parse_one("b.c:(.text+0xe): undefined reference to `f'");
        assert_eq!(d.file, Path::new(BASE).join("b.c").to_string_lossy());
        assert_eq!(d.line, 0);
        assert_eq!(d.message, "undefined reference to `f'");
    }

    #[test]
    fn output_line_points_at_the_diagnostic() {
        let output = "main.c: In function 'main':\nmain.c:6:9: warning: unused variable 'x'\n";
        assert_eq!(parse(output, Path::new(BASE))[0].output_line, 1);
    }

    #[test]
    fn context_and_summary_lines_are_ignored() {
        let output = "main.c: In function 'main':\n    7 |     printf(\"%d\\n\", x)\n      |     ^\ncollect2: error: ld returned 1 exit status\n";
        assert!(parse(output, Path::new(BASE)).is_empty());
    }
}
