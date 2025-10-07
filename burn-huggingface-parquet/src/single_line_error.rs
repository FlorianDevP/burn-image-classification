use core::fmt::{self, Display, Formatter};

use crate::branded_types::{Indented, Raw};

pub struct SerdeError {
    label: String,
    src: String,
    error: serde_json::Error,
}

/// Only prints a single line after, prioritising lines before the error.
pub struct BeforePriorityErrorFormatter<'e> {
    error: &'e SerdeError,
    width: Option<usize>,
    context_lines: usize,
}

pub struct SingleLineErrorFormatter<'e> {
    error: &'e SerdeError,
    width: usize,
    context_lines: usize,
}

impl SerdeError {
    pub fn new(label: String, src: String, error: serde_json::Error) -> Self {
        Self { label, src, error }
    }

    pub fn prioritise_before(&self, context_lines: usize) -> BeforePriorityErrorFormatter<'_> {
        BeforePriorityErrorFormatter::new(self, context_lines)
    }

    pub fn format_single_line(&self, width: usize) -> SingleLineErrorFormatter<'_> {
        SingleLineErrorFormatter::new(self, width)
    }
}

impl Display for SerdeError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let width = f.width().unwrap_or(100);
        self.format_single_line(width).fmt(f)
    }
}

impl<'e> BeforePriorityErrorFormatter<'e> {
    fn new(error: &'e SerdeError, context_lines: usize) -> Self {
        Self {
            error,
            width: None,
            context_lines,
        }
    }

    pub fn with_width(mut self, width: usize) -> Self {
        self.width = Some(width);
        self
    }
}

impl Display for BeforePriorityErrorFormatter<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let Self {
            error: SerdeError { label, src, error },
            width,
            context_lines,
        } = self;
        let width = width.or_else(|| f.width()).unwrap_or(100);

        // start of line text
        let ident = "     | ";
        let ident_len = ident.len();
        // line width without ident
        let width_minus_ident = Indented::new(width, ident_len);

        // zero based line of error
        let error_line_index = error.line() - 1;
        // zero based index of error in src
        let error_col = Indented::from_usize(error.line() * error.column());
        // full context amount of lines, context above + error (1 line) + context below (1 line)
        let full_line_count = context_lines + 2;
        // max columns to print
        let max_full_size = full_line_count * width;
        // columns required for all idents on each line
        let required_idents = ident_len * full_line_count;

        // columns required for all idents on each line above the error
        let idents_above = context_lines * ident_len;
        // columns above without ident
        let columns_above = Indented::new(context_lines * width, idents_above);

        let skip = error_line_index.saturating_sub(*context_lines);
        let mut lines_iter = src.lines().skip(skip);
        let take = error_line_index.saturating_sub(skip);
        let above_lines: Vec<_> = lines_iter.by_ref().take(take).collect();
        let above_lines_columns = Indented::from_usize(
            above_lines
                .iter()
                .map(|line| line.len() + '\n'.len_utf8())
                .sum(),
        );
        let error_line = lines_iter.by_ref().next().expect("error line not found");
        // normalize tabs
        //let error_line = error_line.replace('\t', " ");

        // check if error line fits in whole context, with ident on each line
        let error_line_len = error_line.len();
        if error_line_len + required_idents > max_full_size {
            // error column needs to be relative to error line
            let error_col = error_col.saturating_sub(above_lines_columns);
            // length before or after error (without ident)
            let around_error_length = width_minus_ident.saturating_div(2);
            // start of error line text
            let error_line_start = error_col.saturating_sub(around_error_length);
            // start of whole context
            let start = error_line_start.saturating_sub(columns_above);
            // end of error line text
            let error_line_end = error_col.saturating_add(around_error_length);
            // end of whole context
            let end = error_line_end
                .saturating_add(width_minus_ident)
                .min(Indented::from_usize(error_line_len));

            writeln!(f, "{label}")?;
            // error line does not fit in whole context, so we need to split it
            let text = &error_line[start.inner()..end.inner()];
            // offset of error in slice[start to end]
            let error_col_offset = error_col.saturating_sub(start);
            // wrap line into lines
            let lines = textwrap::wrap(text, width_minus_ident.inner());
            // counter to find error line
            let mut counter = Indented::default();
            for line in lines.iter() {
                let len = Indented::from_usize(line.len());
                let is_error_line = counter < error_col_offset && error_col_offset < counter + len;
                if is_error_line {
                    write!(f, "{:>4} | {line}", error_line_index)?;
                } else {
                    write!(f, "{:>4} | {line}", "")?;
                }
                #[cfg(target_os = "windows")]
                f.write_str(textwrap::LineEnding::CRLF.as_str())?;
                #[cfg(not(target_os = "windows"))]
                f.write_str(textwrap::LineEnding::LF.as_str())?;

                // line contains error
                if is_error_line {
                    let error_index = error_col_offset.saturating_sub(counter);
                    let error_text = format!("Error: {error}");
                    // offset of error in error line
                    let error_offset = error_col_offset
                        .inner()
                        .saturating_sub(error_text.len() / 2);
                    // ensure error fits in the line
                    let error_offset = usize::min(
                        error_offset,
                        width.saturating_sub(ident.len() + error_text.len()),
                    );
                    // Mark the exact column with a caret
                    writeln!(f, "{ident}{:>width$}^", "", width = error_index.inner())?;
                    // print error
                    writeln!(f, "{ident}{:>error_offset$}{error_text}", "")?;

                    {
                        /* writeln!(
                            f,
                            "{start:?} - {error_line_start:?} - {error_col:?}({error_col_offset:?}) - {error_line_end:?} - {end:?} ({error_line_len})",
                        )?; */
                        /* writeln!(
                            f,
                            "{lines:?} {}",
                            lines.iter().map(|line| line.len()).sum::<usize>()
                        )?; */
                    }
                }
                counter += len;
            }
        } else {
            writeln!(f, "Error line does fit in it's line")?;
        }

        /* writeln!(f, "{label}")?;
        let error_index = text.len() / 2;
        let mut counter = 0;
        for line in lines.iter() {
            let len = line.len() - ident.len();
            f.write_str(line)?;
            #[cfg(target_os = "windows")]
            f.write_str(textwrap::LineEnding::CRLF.as_str())?;
            #[cfg(not(target_os = "windows"))]
            f.write_str(textwrap::LineEnding::LF.as_str())?;
            // line contains error
            if counter < error_index && counter + len > error_index {
                let error_index = error_index.saturating_sub(counter);
                let error_text = format!("Error: {error}");
                let error_offset = error_index.saturating_sub(error_text.len() / 2);
                // ensure error fits in the line
                let error_offset = usize::min(
                    error_offset,
                    width.saturating_sub(ident.len() + error_text.len()),
                );
                // Mark the exact column with a caret
                writeln!(f, "{ident}{:>error_index$}^", "")?;
                // print error
                writeln!(f, "{ident}{:>error_offset$}{error_text}", "")?;
            }
            counter += len;
        } */
        Ok(())
    }
}

impl<'e> SingleLineErrorFormatter<'e> {
    fn new(error: &'e SerdeError, width: usize) -> Self {
        Self {
            error,
            width,
            context_lines: 3,
        }
    }

    pub fn with_context_lines(mut self, context_lines: usize) -> Self {
        self.context_lines = context_lines;
        self
    }
}

impl Display for SingleLineErrorFormatter<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let Self {
            error: SerdeError { label, src, error },
            width,
            context_lines,
        } = self;

        let error_line = error.line();
        // index of error in src
        let error_index = error_line * error.column();
        let start = error_index.saturating_sub(*context_lines);
        let end = error_index.saturating_add(*context_lines).min(src.len());
        let text = &src[start..end];
        let initial_indent = format!("{:>4} | ", error_line);
        // start of line text
        let ident = "     | ";
        let options = textwrap::Options::new(*width)
            .initial_indent(&initial_indent)
            .subsequent_indent(ident);
        let lines = textwrap::wrap(text, options);

        writeln!(f, "{label}")?;
        let error_index = text.len() / 2;
        let mut counter = 0;
        for line in lines.iter() {
            let len = line.len() - ident.len();
            f.write_str(line)?;
            #[cfg(target_os = "windows")]
            f.write_str(textwrap::LineEnding::CRLF.as_str())?;
            #[cfg(not(target_os = "windows"))]
            f.write_str(textwrap::LineEnding::LF.as_str())?;
            // line contains error
            if counter < error_index && counter + len > error_index {
                let error_index = error_index.saturating_sub(counter);
                let error_text = format!("Error: {error}");
                let error_offset = error_index.saturating_sub(error_text.len() / 2);
                // ensure error fits in the line
                let error_offset = usize::min(
                    error_offset,
                    width.saturating_sub(ident.len() + error_text.len()),
                );
                // Mark the exact column with a caret
                writeln!(f, "{ident}{:>error_index$}^", "")?;
                // print error
                writeln!(f, "{ident}{:>error_offset$}{error_text}", "")?;
            }
            counter += len;
        }
        Ok(())
    }
}
