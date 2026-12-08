//! The attachment worker child, run through the real binary as the server runs it.

use std::io::Write;
use std::process::{Command, Stdio};

fn run_child(mime: &str, input: &[u8]) -> std::process::Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_fastmail"))
        .args([
            "__attachment-worker",
            &std::process::id().to_string(),
            "text",
            mime,
        ])
        .env_clear()
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(input).unwrap();
    child.wait_with_output().unwrap()
}

#[test]
fn the_child_returns_the_document_text_on_stdout() {
    let out = run_child("text/plain", b"  quarterly figures attached  ");
    assert!(out.status.success());
    assert_eq!(
        String::from_utf8(out.stdout).unwrap(),
        "quarterly figures attached"
    );
}

#[test]
fn the_child_reads_a_document_larger_than_a_pipe_buffer() {
    let body = "line of text\n".repeat(200_000);
    let out = run_child("text/plain", body.as_bytes());
    assert!(out.status.success());
    assert_eq!(out.stdout.len(), body.trim().len());
}

#[test]
fn an_unparseable_document_is_empty_not_a_failure() {
    let out = run_child("application/pdf", b"%PDF-1.7 not really");
    assert!(out.status.success());
    assert!(out.stdout.is_empty());
}

/// A one-page PDF that shows `text` in Helvetica, with a correct xref table.
fn pdf_with_text(text: &str) -> Vec<u8> {
    let stream = format!("BT /F1 12 Tf 72 720 Td ({text}) Tj ET");
    let objects = [
        "<< /Type /Catalog /Pages 2 0 R >>".to_string(),
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_string(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] \
         /Resources << /Font << /F1 4 0 R >> >> /Contents 5 0 R >>"
            .to_string(),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".to_string(),
        format!(
            "<< /Length {} >>\nstream\n{stream}\nendstream",
            stream.len()
        ),
    ];
    let mut pdf = b"%PDF-1.4\n".to_vec();
    let mut offsets = Vec::new();
    for (i, body) in objects.iter().enumerate() {
        offsets.push(pdf.len());
        pdf.extend_from_slice(format!("{} 0 obj\n{body}\nendobj\n", i + 1).as_bytes());
    }
    let xref = pdf.len();
    pdf.extend_from_slice(
        format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1).as_bytes(),
    );
    for offset in offsets {
        pdf.extend_from_slice(format!("{offset:010} 00000 n \n").as_bytes());
    }
    pdf.extend_from_slice(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n",
            objects.len() + 1
        )
        .as_bytes(),
    );
    pdf
}

fn zip_of(files: &[(&str, &[u8])]) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let options =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    for (name, bytes) in files {
        zip.start_file(*name, options).unwrap();
        zip.write_all(bytes).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

#[test]
fn the_child_reads_the_text_of_a_pdf() {
    let out = run_child(
        "application/pdf",
        &pdf_with_text("Quarterly figures attached"),
    );
    assert!(out.status.success());
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(text.contains("Quarterly figures attached"), "got {text:?}");
}

#[test]
fn the_child_reads_documents_inside_an_archive() {
    let archive = zip_of(&[
        ("invoice.pdf", &pdf_with_text("Invoice total due")),
        ("notes.txt", b"Remember the receipts"),
    ]);
    let out = run_child("application/zip", &archive);
    assert!(out.status.success());
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(text.contains("=== invoice.pdf ===\n"), "got {text:?}");
    assert!(text.contains("Invoice total due"), "got {text:?}");
    assert_eq!(
        text.matches("Remember the receipts").count(),
        1,
        "got {text:?}"
    );
}

#[test]
fn an_unknown_job_fails() {
    let out = Command::new(env!("CARGO_BIN_EXE_fastmail"))
        .args([
            "__attachment-worker",
            &std::process::id().to_string(),
            "format-disk",
        ])
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert!(!out.status.success());
}
