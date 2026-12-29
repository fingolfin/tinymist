use std::io::Read;
use std::path::Path;

use tinymist_std::path::PathClean;

use crate::artifact::{cli, GIT_ROOT};

macro_rules! apply_common_filters {
    {} => {
        let mut settings = insta::Settings::clone_current();
        // Env redaction
        // [env: key=value]
        settings.add_filter(r"\[env:\s*([^=]+)=[^\]]*\]", "[env: $1=REDACTED]");
        settings.add_filter(r"tinymist.exe", "tinymist");
        let _bound = settings.bind_to_scope();
    }
}

#[test]
fn test_probe() {
    insta_cmd::assert_cmd_snapshot!(cli().arg("probe"), @"
    success: true
    exit_code: 0
    ----- stdout -----

    ----- stderr -----
    ");
}

#[test]
fn test_help() {
    apply_common_filters!();
    insta_cmd::assert_cmd_snapshot!(cli().arg("--help"), @"
    success: true
    exit_code: 0
    ----- stdout -----
    An integrated language service for Typst.

    Usage: tinymist [OPTIONS] [COMMAND]

    Commands:
      probe       Probe existence (Nop run)
      lsp         Run language server
      dap         Run debug adapter
      preview     Run preview server
      compile     Run compile command like `typst-cli compile`
      lint        Run Tinymist lint checks
      package     Run package tools
      completion  Generate completion script to stdout
      test        Test a document and give summary
      help        Print this message or the help of the given subcommand(s)

    Options:
          --log-filter <LOG_FILTER>  Configure log filter of tinymist [env: TINYMIST_LOG=REDACTED]
      -h, --help                     Print help
      -V, --version                  Print version

    ----- stderr -----
    ");
}

#[test]
fn test_help_lsp() {
    apply_common_filters!();
    insta_cmd::assert_cmd_snapshot!(cli().arg("lsp").arg("--help"), @r#"
    success: true
    exit_code: 0
    ----- stdout -----
    Run language server

    Usage: tinymist lsp [OPTIONS]

    Options:
          --mirror <FILE>
              Mirror the stdin to the file
              
              [default: ""]

          --replay <FILE>
              Replay input from the file
              
              [default: ""]

          --font-path <DIR>
              Add additional directories that are recursively searched for fonts.
              
              If multiple paths are specified, they are separated by the system's path separator (`:` on
              Unix-like systems and `;` on Windows).
              
              [env: TYPST_FONT_PATHS=REDACTED]

          --ignore-system-fonts
              Ensure system fonts won't be searched, unless explicitly included via `--font-path`

      -h, --help
              Print help (see a summary with '-h')

    ----- stderr -----
    "#);
}

#[test]
fn test_help_compile_alias() {
    apply_common_filters!();
    insta_cmd::assert_cmd_snapshot!(cli().arg("c").arg("--help"), @"
    success: true
    exit_code: 0
    ----- stdout -----
    Run compile command like `typst-cli compile`

    Usage: tinymist compile [OPTIONS] <INPUT> [OUTPUT]

    Arguments:
      <INPUT>
              Specify the path to input Typst file

      [OUTPUT]
              Provide the path to output file (PDF, PNG, SVG, or HTML). Use `-` to write output to
              stdout.
              
              For output formats emitting one file per page (PNG & SVG), a page number template must be
              present if the source document renders to multiple pages. Use `{p}` for page numbers,
              `{0p}` for zero padded page numbers and `{t}` for page count. For example,
              `page-{0p}-of-{t}.png` creates `page-01-of-10.png`, `page-02-of-10.png`, and so on.

    Options:
          --name <NAME>
              Give a task name to the document

          --root <DIR>
              Configure the project root (for absolute paths). If the path is relative, it will be
              resolved relative to the current working directory (PWD)
              
              [env: TYPST_ROOT=REDACTED]

          --input <key=value>
              Add a string key-value pair visible through `sys.inputs`

          --font-path <DIR>
              Add additional directories that are recursively searched for fonts.
              
              If multiple paths are specified, they are separated by the system's path separator (`:` on
              Unix-like systems and `;` on Windows).
              
              [env: TYPST_FONT_PATHS=REDACTED]

          --ignore-system-fonts
              Ensure system fonts won't be searched, unless explicitly included via `--font-path`

          --package-path <DIR>
              Specify a custom path to local packages, defaults to system-dependent location
              
              [env: TYPST_PACKAGE_PATH=REDACTED]

          --package-cache-path <DIR>
              Specify a custom path to package cache, defaults to system-dependent location
              
              [env: TYPST_PACKAGE_CACHE_PATH=REDACTED]

          --when <WHEN>
              Configure when to run the task

              Possible values:
              - never:              Never watch to run task
              - onSave:             Run task on saving the document, i.e. on `textDocument/didSave`
                events
              - onType:             Run task on typing, i.e. on `textDocument/didChange` events
              - onDocumentHasTitle: *DEPRECATED* Run task when a document has a title and on saved,
                which is useful to filter out template files
              - script:             Checks by running a typst script

      -f, --format <FORMAT>
              Specify the format of the output file, inferred from the extension by default

              Possible values:
              - pdf:    Export to PDF
              - png:    Export to PNG
              - svg:    Export to SVG
              - html:   Export to HTML
              - bundle: Export to Bundle

          --pages <PAGES>
              Specify which pages to export. When unspecified, all pages are exported.
              
              Pages to export are separated by commas, and can be either simple page numbers (e.g. '2,5'
              to export only pages 2 and 5) or page ranges (e.g. '2,3-6,8-' to export page 2, pages 3 to
              6 (inclusive), page 8 and any pages after it).
              
              Page numbers are one-indexed and correspond to physical page numbers in the document
              (therefore not being affected by the document's page counter).

          --pdf-standard <STANDARD>
              Specify the PDF standards that Typst will enforce conformance with.
              
              If multiple standards are specified, they are separated by commas.

              Possible values:
              - 1.4:  PDF 1.4
              - 1.5:  PDF 1.5
              - 1.6:  PDF 1.6
              - 1.7:  PDF 1.7
              - 2.0:  PDF 2.0
              - a-1b: PDF/A-1b
              - a-1a: PDF/A-1a
              - a-2b: PDF/A-2b
              - a-2u: PDF/A-2u
              - a-2a: PDF/A-2a
              - a-3b: PDF/A-3b
              - a-3u: PDF/A-3u
              - a-3a: PDF/A-3a
              - a-4:  PDF/A-4
              - a-4f: PDF/A-4f
              - a-4e: PDF/A-4e
              - ua-1: PDF/UA-1

          --no-pdf-tags
              By default, even when not producing a `PDF/UA-1` document, a tagged PDF document is
              written to provide a baseline of accessibility. In some circumstances (for example when
              trying to reduce the size of a document) it can be desirable to disable tagged PDF

          --synctex
              Write a `.synctex.gz` file next to the PDF, mapping PDF positions to source lines for
              viewers such as Skim or Okular. Only for PDF output of all pages

          --ppi <PPI>
              Specify the PPI (pixels per inch) to use for PNG export
              
              [default: 144]

          --save-lock
              Save the compilation arguments to the lock file. If `--lockfile` is not set, the lock file
              will be saved in the cwd

          --lockfile <LOCKFILE>
              Specify the path to the lock file. If the path is set, the lockfile will be saved
              (--save-lock)

          --watch
              Watch the input files and export again on every change, like `typst watch`. Prints
              `compiled successfully` after each export

          --on-export <COMMAND>
              Run a command after every successful export in watch mode, with the path of the written
              file as its last argument and in the environment variable `TINYMIST_OUTPUT`. The command
              runs through the system shell, and the next export waits for it; a failure is reported but
              does not stop watching

      -h, --help
              Print help (see a summary with '-h')

    ----- stderr -----
    ");
}

#[test]
fn test_help_compile() {
    apply_common_filters!();
    insta_cmd::assert_cmd_snapshot!(cli().arg("compile").arg("--help"), @"
    success: true
    exit_code: 0
    ----- stdout -----
    Run compile command like `typst-cli compile`

    Usage: tinymist compile [OPTIONS] <INPUT> [OUTPUT]

    Arguments:
      <INPUT>
              Specify the path to input Typst file

      [OUTPUT]
              Provide the path to output file (PDF, PNG, SVG, or HTML). Use `-` to write output to
              stdout.
              
              For output formats emitting one file per page (PNG & SVG), a page number template must be
              present if the source document renders to multiple pages. Use `{p}` for page numbers,
              `{0p}` for zero padded page numbers and `{t}` for page count. For example,
              `page-{0p}-of-{t}.png` creates `page-01-of-10.png`, `page-02-of-10.png`, and so on.

    Options:
          --name <NAME>
              Give a task name to the document

          --root <DIR>
              Configure the project root (for absolute paths). If the path is relative, it will be
              resolved relative to the current working directory (PWD)
              
              [env: TYPST_ROOT=REDACTED]

          --input <key=value>
              Add a string key-value pair visible through `sys.inputs`

          --font-path <DIR>
              Add additional directories that are recursively searched for fonts.
              
              If multiple paths are specified, they are separated by the system's path separator (`:` on
              Unix-like systems and `;` on Windows).
              
              [env: TYPST_FONT_PATHS=REDACTED]

          --ignore-system-fonts
              Ensure system fonts won't be searched, unless explicitly included via `--font-path`

          --package-path <DIR>
              Specify a custom path to local packages, defaults to system-dependent location
              
              [env: TYPST_PACKAGE_PATH=REDACTED]

          --package-cache-path <DIR>
              Specify a custom path to package cache, defaults to system-dependent location
              
              [env: TYPST_PACKAGE_CACHE_PATH=REDACTED]

          --when <WHEN>
              Configure when to run the task

              Possible values:
              - never:              Never watch to run task
              - onSave:             Run task on saving the document, i.e. on `textDocument/didSave`
                events
              - onType:             Run task on typing, i.e. on `textDocument/didChange` events
              - onDocumentHasTitle: *DEPRECATED* Run task when a document has a title and on saved,
                which is useful to filter out template files
              - script:             Checks by running a typst script

      -f, --format <FORMAT>
              Specify the format of the output file, inferred from the extension by default

              Possible values:
              - pdf:    Export to PDF
              - png:    Export to PNG
              - svg:    Export to SVG
              - html:   Export to HTML
              - bundle: Export to Bundle

          --pages <PAGES>
              Specify which pages to export. When unspecified, all pages are exported.
              
              Pages to export are separated by commas, and can be either simple page numbers (e.g. '2,5'
              to export only pages 2 and 5) or page ranges (e.g. '2,3-6,8-' to export page 2, pages 3 to
              6 (inclusive), page 8 and any pages after it).
              
              Page numbers are one-indexed and correspond to physical page numbers in the document
              (therefore not being affected by the document's page counter).

          --pdf-standard <STANDARD>
              Specify the PDF standards that Typst will enforce conformance with.
              
              If multiple standards are specified, they are separated by commas.

              Possible values:
              - 1.4:  PDF 1.4
              - 1.5:  PDF 1.5
              - 1.6:  PDF 1.6
              - 1.7:  PDF 1.7
              - 2.0:  PDF 2.0
              - a-1b: PDF/A-1b
              - a-1a: PDF/A-1a
              - a-2b: PDF/A-2b
              - a-2u: PDF/A-2u
              - a-2a: PDF/A-2a
              - a-3b: PDF/A-3b
              - a-3u: PDF/A-3u
              - a-3a: PDF/A-3a
              - a-4:  PDF/A-4
              - a-4f: PDF/A-4f
              - a-4e: PDF/A-4e
              - ua-1: PDF/UA-1

          --no-pdf-tags
              By default, even when not producing a `PDF/UA-1` document, a tagged PDF document is
              written to provide a baseline of accessibility. In some circumstances (for example when
              trying to reduce the size of a document) it can be desirable to disable tagged PDF

          --synctex
              Write a `.synctex.gz` file next to the PDF, mapping PDF positions to source lines for
              viewers such as Skim or Okular. Only for PDF output of all pages

          --ppi <PPI>
              Specify the PPI (pixels per inch) to use for PNG export
              
              [default: 144]

          --save-lock
              Save the compilation arguments to the lock file. If `--lockfile` is not set, the lock file
              will be saved in the cwd

          --lockfile <LOCKFILE>
              Specify the path to the lock file. If the path is set, the lockfile will be saved
              (--save-lock)

          --watch
              Watch the input files and export again on every change, like `typst watch`. Prints
              `compiled successfully` after each export

          --on-export <COMMAND>
              Run a command after every successful export in watch mode, with the path of the written
              file as its last argument and in the environment variable `TINYMIST_OUTPUT`. The command
              runs through the system shell, and the next export waits for it; a failure is reported but
              does not stop watching

      -h, --help
              Print help (see a summary with '-h')

    ----- stderr -----
    ");
}

#[test]
fn test_help_preview() {
    apply_common_filters!();
    insta_cmd::assert_cmd_snapshot!(cli().arg("preview").arg("--help"), @r#"
    success: true
    exit_code: 0
    ----- stdout -----
    Run preview server

    Usage: tinymist preview [OPTIONS] [INPUT]

    Arguments:
      [INPUT]
              Specify the path to input Typst file. If the path is relative, it will be resolved
              relative to the current working directory (PWD)

    Options:
          --format <FORMAT>
              Configure the preview output format.
              
              `tinymist preview` does not write an output file, so this selects the Typst compilation
              target used by the live preview.

              Possible values:
              - paged:  The current export target is for PDF, PNG, and SVG export
              - html:   The current export target is for HTML export
              - bundle: The current export target is for bundle export
              
              [default: paged]

          --preview-mode <MODE>
              Configure the preview mode

              Possible values:
              - document: Would like to preview a regular document
              - slide:    Would like to preview slides
              
              [default: document]

          --page-title <TITLE>
              Set the preview page title.
              
              If not specified, the title falls back to the input filename when available, or otherwise
              to `"Typst Preview"`.

          --partial-rendering <ENABLE_PARTIAL_RENDERING>
              Only render visible part of the document.
              
              This can improve performance but still being experimental.
              
              [possible values: true, false]

          --invert-colors <INVERT_COLORS>
              Configure the way to invert colors of the preview.
              
              This is useful for dark themes without cost.
              
              Please note you could see the original colors when you hover elements in the preview.
              
              It is also possible to specify strategy to each element kind by an object map in JSON
              format.
              
              Possible element kinds: - `image`: Images in the preview. - `rest`: Rest elements in the
              preview.
              
              By default, the preview will never invert colors.
              
              ## Example
              
              By string:
              
              ```shell --invert-colors=auto ```
              
              By element:
              
              ```shell --invert-colors='{"rest": "always", "image": "never"}' ```

          --root <DIR>
              Configure the project root (for absolute paths)

          --font-path <DIR>
              Add additional directories that are recursively searched for fonts.
              
              If multiple paths are specified, they are separated by the system's path separator (`:` on
              Unix-like systems and `;` on Windows).
              
              [env: TYPST_FONT_PATHS=REDACTED]

          --ignore-system-fonts
              Ensure system fonts won't be searched, unless explicitly included via `--font-path`

          --package-path <DIR>
              Specify a custom path to local packages, defaults to system-dependent location
              
              [env: TYPST_PACKAGE_PATH=REDACTED]

          --package-cache-path <DIR>
              Specify a custom path to package cache, defaults to system-dependent location
              
              [env: TYPST_PACKAGE_CACHE_PATH=REDACTED]

          --pdf-standard <STANDARD>
              Specify the PDF standards that Typst will enforce conformance with.
              
              If multiple standards are specified, they are separated by commas.

              Possible values:
              - 1.4:  PDF 1.4
              - 1.5:  PDF 1.5
              - 1.6:  PDF 1.6
              - 1.7:  PDF 1.7
              - 2.0:  PDF 2.0
              - a-1b: PDF/A-1b
              - a-1a: PDF/A-1a
              - a-2b: PDF/A-2b
              - a-2u: PDF/A-2u
              - a-2a: PDF/A-2a
              - a-3b: PDF/A-3b
              - a-3u: PDF/A-3u
              - a-3a: PDF/A-3a
              - a-4:  PDF/A-4
              - a-4f: PDF/A-4f
              - a-4e: PDF/A-4e
              - ua-1: PDF/UA-1

          --no-pdf-tags
              By default, even when not producing a `PDF/UA-1` document, a tagged PDF document is
              written to provide a baseline of accessibility. In some circumstances (for example when
              trying to reduce the size of a document) it can be desirable to disable tagged PDF

          --ppi <PPI>
              Specify the PPI (pixels per inch) to use for PNG export
              
              [default: 144]

          --features <FEATURES>
              Enable in-development features that may be changed or removed at any time

              Possible values:
              - html:        The HTML feature
              - a11y-extras: The A11yExtras feature
              - bundle:      The bundle export feature
              
              [env: TYPST_FEATURES=REDACTED]

          --input <key=value>
              Add a string key-value pair visible through `sys.inputs`.
              
              ### Examples
              
              Tell the script that `sys.inputs.foo` is `"bar"` (type: `str`).
              
              ```bash tinymist compile --input foo=bar ```

          --cert <CERT_PATH>
              Specify the path to CA certificate file for network access, especially for downloading
              typst packages
              
              [env: TYPST_CERT=REDACTED]

          --host <HOST>
              (Deprecated) Configure (File) Host address for the preview server.
              
              Note: if it equals to `data_plane_host`, same address will be used.
              
              [default: ""]

          --open
              Open the preview in the browser after compilation. If `--no-open` is set, this flag will
              be ignored

          --no-open
              Don't open the preview in the browser after compilation. If `--open` is set as well, this
              flag will win

          --verbose
              Emit INFO level logging. The default is WARN

      -h, --help
              Print help (see a summary with '-h')

    ----- stderr -----
    "#);
}
#[test]
fn test_compile() {
    const INPUT_REL: &str = "tests/workspaces/individuals/tiny.typ";

    std::env::set_var("RUST_BACKTRACE", "full");
    let cwd = GIT_ROOT.clone();
    let root = cwd.join("target/e2e/tinymist-cli");

    std::env::set_current_dir(&cwd).expect("should change current directory");
    tinymist_std::fs::paths::temp_dir_in(root, |tmp| {
        let abs_out = tmp.clean();
        let rel_out = abs_out.strip_prefix(&cwd).expect("path should be stripped");

        assert!(cwd.is_absolute(), "cwd should be absolute {cwd:?}");
        assert!(abs_out.is_absolute(), "abs_out should be absolute {abs_out:?}");
        assert!(rel_out.is_relative(), "rel_out should be relative {rel_out:?}");

        // absolute INPUT, absolute OUTPUT
        insta_cmd::assert_cmd_snapshot!(cli().arg("compile").arg(cwd.join(INPUT_REL)).arg(abs_out.join("test1.pdf")), @"
        success: true
        exit_code: 0
        ----- stdout -----

        ----- stderr -----
        ");
        // absolute INPUT, relative OUTPUT
        insta_cmd::assert_cmd_snapshot!(cli().arg("compile").arg(cwd.join(INPUT_REL)).arg(rel_out.join("test2.pdf")), @"
        success: true
        exit_code: 0
        ----- stdout -----

        ----- stderr -----
        ");
        // relative INPUT, absolute OUTPUT
        insta_cmd::assert_cmd_snapshot!(cli().arg("compile").arg(INPUT_REL).arg(abs_out.join("test3.pdf")), @"
        success: true
        exit_code: 0
        ----- stdout -----

        ----- stderr -----
        ");
        // relative INPUT, relative OUTPUT
        insta_cmd::assert_cmd_snapshot!(cli().arg("compile").arg(INPUT_REL).arg(rel_out.join("test4.pdf")), @"
        success: true
        exit_code: 0
        ----- stdout -----

        ----- stderr -----
        ");

        for i in 1..=4 {
            let output = rel_out.join(format!("test{i}.pdf"));
            assert!(output.exists(), "output file should exist: {output:?}");
        }

        Ok(())
    })
    .expect("test should succeed");
}

#[test]
fn test_compile_alias() {
    const INPUT_REL: &str = "tests/workspaces/individuals/tiny.typ";

    std::env::set_var("RUST_BACKTRACE", "full");
    let cwd = GIT_ROOT.clone();
    let root = cwd.join("target/e2e/tinymist-cli");

    std::env::set_current_dir(&cwd).expect("should change current directory");
    tinymist_std::fs::paths::temp_dir_in(root, |tmp| {
        let abs_out = tmp.clean();
        let rel_out = abs_out.strip_prefix(&cwd).expect("path should be stripped");

        assert!(cwd.is_absolute(), "cwd should be absolute {cwd:?}");
        assert!(abs_out.is_absolute(), "abs_out should be absolute {abs_out:?}");
        assert!(rel_out.is_relative(), "rel_out should be relative {rel_out:?}");

        // Test the 'c' alias with relative INPUT and OUTPUT
        insta_cmd::assert_cmd_snapshot!(cli().arg("c").arg(INPUT_REL).arg(rel_out.join("test_alias.pdf")), @"
        success: true
        exit_code: 0
        ----- stdout -----

        ----- stderr -----
        ");

        let output = rel_out.join("test_alias.pdf");
        assert!(output.exists(), "output file should exist: {output:?}");

        Ok(())
    })
    .expect("test should succeed");
}

/// A running `compile --watch`, killed when the test ends, on failure as well.
struct WatchProcess {
    child: std::process::Child,
    stderr_lines: std::sync::mpsc::Receiver<String>,
}

impl WatchProcess {
    fn start(command: &mut std::process::Command) -> Self {
        use std::io::{BufRead, BufReader};
        use std::process::Stdio;

        // The open stdin blocks a hook that reads it, unless the hook gets its own.
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .expect("should start the watch process");
        let stderr = child.stderr.take().expect("stderr should be piped");

        // Status lines arrive on stderr; a thread forwards them so that the
        // test can wait with a timeout.
        let (tx, stderr_lines) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            for line in BufReader::new(stderr).lines() {
                let Ok(line) = line else { break };
                if tx.send(line).is_err() {
                    break;
                }
            }
        });

        Self {
            child,
            stderr_lines,
        }
    }

    /// Returns the lines up to the next status line, or `None` if none arrives
    /// in time.
    fn next_report(&self, timeout: std::time::Duration) -> Option<Vec<String>> {
        let deadline = std::time::Instant::now() + timeout;
        let mut lines = Vec::new();
        loop {
            let left = deadline.saturating_duration_since(std::time::Instant::now());
            let line = self.stderr_lines.recv_timeout(left).ok()?;
            let is_status = line.starts_with("compiled ") || line.starts_with("export failed");
            lines.push(line);
            if is_status {
                return Some(lines);
            }
        }
    }

    /// Returns the next status line, or `None` if none arrives in time.
    fn next_status(&self, timeout: std::time::Duration) -> Option<String> {
        self.next_report(timeout)?.pop()
    }
}

impl Drop for WatchProcess {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Writes an executable shell script.
fn write_hook(path: &std::path::Path, script: &str) {
    std::fs::write(path, script).expect("should write hook");

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755))
            .expect("should make hook executable");
    }
}

#[test]
fn test_compile_watch() {
    use std::time::Duration;

    let cwd = GIT_ROOT.clone();
    let root = cwd.join("target/e2e/tinymist-cli");

    std::env::set_current_dir(&cwd).expect("should change current directory");
    tinymist_std::fs::paths::temp_dir_in(root, |tmp| {
        // A private copy of the book workspace, since the test edits a chapter.
        let tmp = tmp.clean();
        let fixture = cwd.join("tests/workspaces/book");
        let book = tmp.join("workspace");
        std::fs::create_dir_all(book.join("chapters")).expect("should create workspace");
        for rel in ["main.typ", "chapters/chapter1.typ", "chapters/chapter2.typ"] {
            std::fs::copy(fixture.join(rel), book.join(rel)).expect("should copy fixture");
        }
        let out = tmp.join("book.pdf");

        // On Unix, a hook script records every export.
        let exports_log = tmp.join("exports.log");
        let hook = tmp.join("hook.sh");
        let mut command = cli();
        command
            .arg("compile")
            .arg("--watch")
            .arg("--root")
            .arg(&book)
            .arg(book.join("main.typ"))
            .arg(&out);
        if cfg!(unix) {
            let script = format!(
                "#!/bin/sh\nprintf '%s\\n' \"$1\" >> \"{}\"\n",
                exports_log.display()
            );
            write_hook(&hook, &script);
            command.arg("--on-export").arg(&hook);
        }

        let watch = WatchProcess::start(&mut command);

        let first_status = watch.next_status(Duration::from_secs(120));
        assert_eq!(first_status.as_deref(), Some("compiled successfully"));
        let first = std::fs::read(&out).expect("pdf should exist after the first compilation");

        // Editing a dependency triggers another compilation and export. The
        // file watches are installed shortly after the first compilation, so
        // an edit that comes too early is repeated.
        let chapter = book.join("chapters/chapter2.typ");
        let mut second_status = None;
        for _ in 0..6 {
            let mut text = std::fs::read_to_string(&chapter).expect("should read chapter");
            text.push_str("\nAppended while watching.\n");
            std::fs::write(&chapter, text).expect("should edit chapter");
            second_status = watch.next_status(Duration::from_secs(10));
            if second_status.is_some() {
                break;
            }
        }
        assert_eq!(second_status.as_deref(), Some("compiled successfully"));
        let second = std::fs::read(&out).expect("pdf should exist after the second compilation");
        assert_ne!(
            first, second,
            "the pdf should be exported again with the edited chapter"
        );

        // A slow compilation can make the loop above edit twice, so this
        // counts at least two exports.
        if cfg!(unix) {
            let log = std::fs::read_to_string(&exports_log).expect("hook should have run");
            let exports: Vec<&str> = log.lines().collect();
            assert!(exports.len() >= 2, "hook should run per export: {log}");
            assert!(
                exports.iter().all(|path| *path == out.to_str().unwrap()),
                "hook should get the written file: {log}"
            );
        }

        Ok(())
    })
    .expect("test should succeed");
}

/// Changes that arrive during an export wait for it, so hooks never overlap.
#[cfg(unix)]
#[test]
fn test_compile_watch_exports_one_at_a_time() {
    use std::time::Duration;

    let cwd = GIT_ROOT.clone();
    let root = cwd.join("target/e2e/tinymist-cli");

    std::env::set_current_dir(&cwd).expect("should change current directory");
    tinymist_std::fs::paths::temp_dir_in(root, |tmp| {
        let tmp = tmp.clean();
        let (main, out) = (tmp.join("main.typ"), tmp.join("out.html"));
        std::fs::write(&main, "= Heading\n").expect("should write document");

        let exports_log = tmp.join("exports.log");
        let hook = tmp.join("hook.sh");
        let log = exports_log.display();
        let script =
            format!("#!/bin/sh\necho start >> \"{log}\"\nsleep 1\necho end >> \"{log}\"\n");
        write_hook(&hook, &script);

        let watch = WatchProcess::start(
            cli()
                .arg("compile")
                .arg("--watch")
                .arg("--root")
                .arg(&tmp)
                .arg(&main)
                .arg(&out)
                .arg("--on-export")
                .arg(&hook),
        );
        let first_status = watch.next_status(Duration::from_secs(120));
        assert_eq!(first_status.as_deref(), Some("compiled successfully"));

        // Three changes inside the duration of one hook.
        for version in 1..=3 {
            std::fs::write(&main, format!("Version {version}\n")).expect("should edit document");
            std::thread::sleep(Duration::from_millis(300));
        }
        while watch.next_status(Duration::from_secs(3)).is_some() {}

        let log = std::fs::read_to_string(&exports_log).expect("hook should have run");
        let events: Vec<&str> = log.lines().collect();
        assert!(events.len() > 2, "changes should export again: {log}");
        for event in events.chunks(2) {
            assert_eq!(event, ["start", "end"], "hooks should not overlap: {log}");
        }
        let output = std::fs::read_to_string(&out).expect("should read the output");
        assert!(output.contains("Version 3"), "the newest version: {output}");

        Ok(())
    })
    .expect("test should succeed");
}

/// Each version's diagnostics are printed once, followed by its status, and
/// versions are reported in order, even if a version breaks while the previous
/// one is still being exported.
#[cfg(unix)]
#[test]
fn test_compile_watch_reports_in_order() {
    use std::time::Duration;

    const TIMEOUT: Duration = Duration::from_secs(120);

    let root = GIT_ROOT.join("target/e2e/tinymist-cli");
    tinymist_std::fs::paths::temp_dir_in(root, |tmp| {
        let tmp = tmp.clean();
        let (main, out) = (tmp.join("main.typ"), tmp.join("out.html"));
        let write = |text: &str| {
            let source = format!("#set text(font: \"no-such-font\")\n{text}\n");
            std::fs::write(&main, source).expect("should write document");
        };
        let output = || std::fs::read_to_string(&out).expect("should read the output");

        // Reads stdin to its end, which must not block.
        let (hook, started) = (tmp.join("hook.sh"), tmp.join("started"));
        let script = format!(
            "#!/bin/sh\ncat\necho >> \"{}\"\nsleep 1\n",
            started.display()
        );
        write_hook(&hook, &script);
        let hook_runs =
            || std::fs::read_to_string(&started).map_or(0, |started| started.lines().count());

        write("First");
        let watch = WatchProcess::start(
            cli()
                .arg("compile")
                .arg("--watch")
                .arg(&main)
                .arg(&out)
                .arg("--on-export")
                .arg(&hook),
        );
        let next = || {
            let report = watch.next_report(TIMEOUT).expect("should report a status");
            let text = report.join("\n");
            let count = |message| text.matches(message).count();
            let warnings = count("warning: unknown font family");
            let errors = count("error: unknown variable");
            (warnings, errors, report.last().cloned().unwrap_or_default())
        };

        let success = "compiled successfully".to_string();
        assert_eq!(next(), (1, 0, success.clone()));
        assert!(output().contains("First"));

        // The file watches are installed shortly after the first compilation.
        std::thread::sleep(Duration::from_secs(1));
        write("Second");
        let deadline = std::time::Instant::now() + TIMEOUT;
        while hook_runs() < 2 {
            assert!(std::time::Instant::now() < deadline, "should export again");
            std::thread::sleep(Duration::from_millis(10));
        }
        write("#undefined");
        assert_eq!(next(), (1, 0, success.clone()));
        let (_, errors, status) = next();
        assert_eq!((errors, &*status), (1, "compiled with errors"));
        assert!(output().contains("Second"), "the last good output is kept");
        assert_eq!(hook_runs(), 2, "no hook for a version with errors");

        write("Third");
        assert_eq!(next(), (1, 0, success));
        assert!(output().contains("Third"));

        Ok(())
    })
    .expect("test should succeed");
}

/// A bundle is compiled as a bundle. Its export needs a feature that `compile`
/// cannot enable yet, so this compares the errors.
#[test]
fn test_compile_watch_bundle() {
    let root = GIT_ROOT.join("target/e2e/tinymist-cli");
    tinymist_std::fs::paths::temp_dir_in(root, |tmp| {
        let tmp = tmp.clean();
        std::fs::write(tmp.join("main.typ"), "#asset(\"a.txt\", \"A\")\n")
            .expect("should write document");

        let bundle = |watch: &[&str]| {
            let mut command = cli();
            command.current_dir(&tmp).env_remove("TYPST_FEATURES");
            command.args(["compile", "--format", "bundle", "main.typ", "out"]);
            command.args(watch);
            command
        };
        let one_shot = bundle(&[]).output().expect("should run compile");
        let one_shot = String::from_utf8_lossy(&one_shot.stderr);

        let watch = WatchProcess::start(&mut bundle(&["--watch"]));
        let mut report = watch
            .next_report(std::time::Duration::from_secs(120))
            .expect("should report a status");
        assert_eq!(report.pop().as_deref(), Some("compiled with errors"));
        assert_eq!(report, one_shot.lines().collect::<Vec<_>>());

        Ok(())
    })
    .expect("test should succeed");
}

/// `--save-lock` records the same project as in a run without `--watch`.
#[test]
fn test_compile_watch_saves_lock() {
    use std::time::Duration;

    const ARGS: [&str; 6] = ["--name", "book", "--input", "k=v", "main.typ", "out.pdf"];

    let cwd = GIT_ROOT.clone();
    let root = cwd.join("target/e2e/tinymist-cli");

    std::env::set_current_dir(&cwd).expect("should change current directory");
    tinymist_std::fs::paths::temp_dir_in(root, |tmp| {
        let tmp = tmp.clean();
        std::fs::write(tmp.join("main.typ"), "= Heading\n").expect("should write document");
        let lock = tmp.join("tinymist.lock");

        let status = cli()
            .current_dir(&tmp)
            .args(["compile", "--save-lock"])
            .args(ARGS)
            .status()
            .expect("should run compile");
        assert!(status.success());
        let one_shot = std::fs::read_to_string(&lock).expect("should write lock file");
        std::fs::remove_file(&lock).expect("should remove lock file");

        let mut command = cli();
        command
            .current_dir(&tmp)
            .args(["compile", "--watch", "--save-lock"])
            .args(ARGS);
        let watch = WatchProcess::start(&mut command);
        let status = watch.next_status(Duration::from_secs(120));
        assert_eq!(status.as_deref(), Some("compiled successfully"));

        let watched = std::fs::read_to_string(&lock).expect("should write lock file");
        assert_eq!(watched, one_shot);

        Ok(())
    })
    .expect("test should succeed");
}

#[test]
fn test_compile_save_lock() {
    let cwd = GIT_ROOT.clone();
    let root = cwd.join("target/e2e/tinymist-cli");

    tinymist_std::fs::paths::temp_dir_in(root, |tmp| {
        // Fails to compile unless `--input k=v` reaches `sys.inputs`.
        std::fs::write(tmp.join("main.typ"), "#sys.inputs.k\n")?;

        // Font paths from the environment would end up in the lock.
        let mut cmd = cli();
        cmd.current_dir(tmp).env_remove("TYPST_FONT_PATHS");
        insta_cmd::assert_cmd_snapshot!(cmd.args(["compile", "--save-lock", "--input", "k=v", "main.typ"]), @"
        success: true
        exit_code: 0
        ----- stdout -----

        ----- stderr -----
        ");

        let lock = std::fs::read_to_string(tmp.join("tinymist.lock"))?;
        insta::assert_snapshot!(lock, @r#"
        # This file is automatically @generated by tinymist.
        # It is not intended for manual editing.
        version = "0.1.0-beta0"

        [[document]]
        id = "file:main.typ"
        inputs = [["k", "v"]]
        main = "file:main.typ"
        system-fonts = true

        [[route]]
        id = "file:main.typ"
        priority = 256

        [[task]]
        document = "file:main.typ"
        id = "file:main.typ"
        type = "export-pdf"
        when = "never"
        "#);

        Ok(())
    })
    .expect("test should succeed");
}

/// Reads a SyncTeX file, which is gzip-compressed text.
fn read_synctex(path: &Path) -> String {
    let file = std::fs::File::open(path).expect("synctex file should exist");
    let mut text = String::new();
    flate2::read::GzDecoder::new(file)
        .read_to_string(&mut text)
        .expect("synctex file should be gzip-compressed text");
    text
}

/// Scaled points, the unit of SyncTeX coordinates.
fn sp(pt: f64) -> i64 {
    (pt * 65536.0 * 72.27 / 72.0).round() as i64
}

/// An hbox record `(tag,line:x,y:width,height,depth`.
#[derive(Debug)]
struct HBox {
    line: usize,
    x: i64,
    y: i64,
    width: i64,
    height: i64,
    depth: i64,
}

fn hbox(record: &str) -> HBox {
    let (_, rest) = record.split_once(',').expect("record should have a tag");
    let mut fields = rest.split([':', ',']);
    let mut field = || fields.next().expect("record should have all fields");
    HBox {
        line: field().parse().expect("line"),
        x: field().parse().expect("x"),
        y: field().parse().expect("y"),
        width: field().parse().expect("width"),
        height: field().parse().expect("height"),
        depth: field().parse().expect("depth"),
    }
}

/// The hbox records of each page.
fn hboxes_by_page(text: &str) -> Vec<Vec<HBox>> {
    let mut pages = Vec::new();
    for line in text.lines() {
        if line.starts_with('{') {
            pages.push(Vec::new());
        } else if line.starts_with('(') {
            pages
                .last_mut()
                .expect("hbox inside a page")
                .push(hbox(line));
        }
    }
    pages
}

/// Compiles `main.typ`, with the given extra files, to a PDF with a SyncTeX
/// file, and returns that file's text.
fn compile_synctex(files: &[(&str, &str)]) -> String {
    let root = GIT_ROOT.join("target/e2e/tinymist-cli");
    let mut text = String::new();
    tinymist_std::fs::paths::temp_dir_in(root, |tmp| {
        let tmp = tmp.clean();
        for (name, content) in files {
            std::fs::write(tmp.join(name), content).expect("should write the source");
        }

        let out = tmp.join("main.pdf");
        let status = cli()
            .arg("compile")
            .arg("--synctex")
            .arg(tmp.join("main.typ"))
            .arg(&out)
            .status();
        assert!(status.expect("should run").success());

        text = read_synctex(&out.with_extension("synctex.gz"));
        Ok(())
    })
    .expect("test should succeed");
    text
}

#[test]
fn test_compile_synctex_records() {
    const SOURCE: &str = "\
#set page(width: 300pt, height: 300pt, margin: 0pt)
#outline()

= Alpha

first source line
second source line

#place(top + left, dx: 100pt, dy: 200pt, scale(200%, origin: top + left)[Scaled])
#place(top + left, dx: 0pt, dy: 250pt)[Scaled]
#place(top + left, dx: 250pt, dy: 20pt, rotate(90deg, origin: top + left)[Rotated text])
";
    const HEADING: usize = 4;
    const FIRST: usize = 6;
    const SECOND: usize = 7;
    const SCALED: usize = 9;
    const UNSCALED: usize = 10;
    const ROTATED: usize = 11;

    let text = compile_synctex(&[("main.typ", SOURCE)]);
    let hboxes = text
        .lines()
        .filter(|l| l.starts_with('('))
        .map(hbox)
        .collect::<Vec<_>>();
    let on_line = |line| hboxes.iter().filter(|h| h.line == line).collect::<Vec<_>>();
    let only = |line| match on_line(line)[..] {
        [hbox] => hbox,
        _ => panic!("one record on line {line}: {hboxes:?}"),
    };

    // The outline renders "Alpha" as well, with the heading's span.
    only(HEADING);

    // One typeset line from two source lines gives one record per source line.
    let (first, second) = (only(FIRST), only(SECOND));
    assert_eq!(first.y, second.y, "both on the same typeset line");
    assert!(first.x < second.x, "second source line further right");

    // The scaled text sits at the place offset, not at the origin of its group,
    // and its box is scaled as well.
    let (scaled, unscaled) = (only(SCALED), only(UNSCALED));
    assert_eq!(scaled.x, sp(100.0));
    assert!(scaled.y > sp(200.0), "baseline below the place offset");
    for (big, small) in [
        (scaled.width, unscaled.width),
        (scaled.height, unscaled.height),
    ] {
        assert!(
            (big - 2 * small).abs() <= 2,
            "scaled twice: {scaled:?} {unscaled:?}"
        );
    }

    // Text turned upright gives a box taller than wide.
    let rotated = only(ROTATED);
    assert!(
        rotated.width < rotated.height + rotated.depth,
        "{rotated:?}"
    );
}

#[test]
fn test_compile_synctex_generated_text() {
    // Text that an expression generates maps to the expression, not to the
    // source after it. The reference on page 2 renders with detached spans, so
    // that page has no record.
    const SOURCE: &str = "\
#set page(width: 300pt, height: 300pt, margin: 10pt)
#(\"ABCDEFGHIJ\" * 10)

// comment a
// comment b

#lorem(80)

#set heading(numbering: \"1.\")
= Alpha <a>
#pagebreak()
@a
";
    const GENERATED: usize = 2;
    const LOREM: usize = 7;
    const HEADING: usize = 10;

    let pages = hboxes_by_page(&compile_synctex(&[("main.typ", SOURCE)]));
    assert_eq!(pages.len(), 2, "{pages:?}");
    for hbox in pages.iter().flatten() {
        assert!(
            [GENERATED, LOREM, HEADING].contains(&hbox.line),
            "no record on other lines: {pages:?}"
        );
    }

    // Every typeset line of the paragraph has a record, up to the last.
    let mut lorem_lines = pages[0]
        .iter()
        .filter(|hbox| hbox.line == LOREM)
        .map(|hbox| hbox.y)
        .collect::<Vec<_>>();
    lorem_lines.dedup();
    assert!(
        lorem_lines.len() >= 4,
        "lorem covers several lines: {pages:?}"
    );

    assert!(
        pages[0].iter().any(|hbox| hbox.line == GENERATED),
        "{pages:?}"
    );
    assert!(pages[1].is_empty(), "{pages:?}");
}

#[test]
fn test_compile_synctex_unmapped_pages() {
    // A page without text has no box, rather than one with an invented
    // location; later pages keep theirs.
    let text = compile_synctex(&[
        (
            "main.typ",
            "#rect()\n#pagebreak()\n#include \"chapter.typ\"\n",
        ),
        ("chapter.typ", "Chapter first line\n"),
    ]);
    assert!(text.contains("\n{1\n}1\n{2\n[1,1:"), "{text}");
    assert_eq!(hboxes_by_page(&text)[1].len(), 1, "{text}");

    let text = compile_synctex(&[("main.typ", "#rect()\n")]);
    assert!(!text.contains("Input:"), "{text}");
    assert!(text.contains("\nContent:\n{1\n}1\nPostamble:\n"), "{text}");
}

#[test]
fn test_compile_synctex_clipped_text() {
    // Clipped text keeps only its visible part: wholly hidden text has no
    // record, and partly hidden text a box within the clip. Nested clips
    // intersect: the inner one alone would show the whole word.
    const SOURCE: &str = "\
#set page(width: 300pt, height: 300pt, margin: 0pt)
#place(top + left, dx: 65pt, dy: 20pt)[The visible line is here.]
#place(top + left, dx: 0pt, dy: 20pt, box(width: 12pt, height: 20pt, clip: true)[#place(top + left, dx: 80pt)[Hidden]])
#place(top + left, dx: 10pt, dy: 100pt, box(width: 20pt, height: 20pt, clip: true)[Partlyhidden])
#place(top + left, dx: 10pt, dy: 150pt, box(width: 20pt, height: 20pt, clip: true, box(width: 200pt, height: 20pt, clip: true)[Nestedpartlyhidden]))
";
    const VISIBLE: usize = 2;
    const HIDDEN: usize = 3;
    const PARTLY: usize = 4;
    const NESTED: usize = 5;

    let text = compile_synctex(&[("main.typ", SOURCE)]);
    let hboxes = hboxes_by_page(&text).remove(0);
    let on_line = |line| hboxes.iter().filter(|h| h.line == line).collect::<Vec<_>>();

    assert_eq!(on_line(VISIBLE).len(), 1, "{hboxes:?}");
    assert!(on_line(HIDDEN).is_empty(), "{hboxes:?}");
    for (line, x) in [(PARTLY, 10.0), (NESTED, 10.0)] {
        let [hbox] = on_line(line)[..] else {
            panic!("one record on line {line}: {hboxes:?}");
        };
        assert_eq!(hbox.x, sp(x), "{hbox:?}");
        assert!(hbox.width <= sp(20.0), "within the clip: {hbox:?}");
    }
}

#[test]
fn test_compile_synctex_long_outline() {
    // The outline breaks across pages. Typst then lays out the footnote, the
    // cell beside it and the page headers before the tag that ends the entry at
    // the break. Only the entries themselves have no record.
    const SOURCE: &str = "\
#set page(width: 300pt, height: 120pt, margin: 20pt, header: [Header])
Preface.#footnote[A note.]
#let title = [Passed as variable]
#grid(columns: 2, outline(title: none), [
  Text beside the outline.
])
#pagebreak()
= One
= Two with `raw` and $x$
#heading(title)
= Four
= Five
= Six
= Seven
";
    const HEADER: usize = 1;
    const FOOTNOTE: usize = 2;
    const TITLE: usize = 3;
    const BESIDE: usize = 5;
    const HEADINGS: [usize; 6] = [8, 9, 11, 12, 13, 14];

    let pages = hboxes_by_page(&compile_synctex(&[("main.typ", SOURCE)]));
    let pages_of = |line| {
        let on_page = |page: &Vec<HBox>| page.iter().any(|hbox| hbox.line == line);
        (1..=pages.len())
            .filter(|number| on_page(&pages[number - 1]))
            .collect::<Vec<_>>()
    };

    let last_outline_page = pages_of(HEADINGS[0])[0] - 1;
    assert!(last_outline_page >= 2, "the outline breaks: {pages:?}");
    assert_eq!(pages_of(HEADER), (1..=pages.len()).collect::<Vec<_>>());
    let footnote = pages[0].iter().filter(|hbox| hbox.line == FOOTNOTE);
    assert!(footnote.count() >= 2, "text and footnote: {pages:?}");
    assert_eq!(pages_of(BESIDE), [1], "{pages:?}");
    for line in HEADINGS.into_iter().chain([TITLE]) {
        let [page] = pages_of(line)[..] else {
            panic!("heading on line {line} is on one page: {pages:?}");
        };
        assert!(page > last_outline_page, "not in the outline: {pages:?}");
    }
}

#[test]
fn test_compile_synctex_clipped_outline() {
    // The last entry of the outline ends in the second column, which is clipped
    // away entirely. The text after the box must keep its records.
    const SOURCE: &str = "\
#set page(width: 300pt, height: 200pt, margin: 20pt)
#box(width: 50%, clip: true, box(width: 200%, height: 60pt, columns(2, block(clip: true, outline()))))

After the box.
#pagebreak()
= One
= Two
= Three
= Four
= Five
";
    let pages = hboxes_by_page(&compile_synctex(&[("main.typ", SOURCE)]));
    let lines = |page: usize| pages[page].iter().map(|hbox| hbox.line).collect::<Vec<_>>();
    assert_eq!(lines(0), [2, 4], "{pages:?}");
    assert_eq!(lines(1), [6, 7, 8, 9, 10], "{pages:?}");
}

#[test]
fn test_compile_synctex_bleed() {
    // The PDF page includes the bleed, and the page content starts after the
    // left and top bleed; the records must match.
    const SOURCE: &str = "\
#set page(width: 150pt, height: 150pt, margin: 10pt, bleed: (top: 24pt, left: 16pt))
First paragraph.
";
    let text = compile_synctex(&[("main.typ", SOURCE)]);
    let (width, height) = (sp(150.0 + 16.0), sp(150.0 + 24.0));
    assert!(
        text.contains(&format!("\n[1,2:0,{height}:{width},{height},0\n")),
        "page box with bleed: {text}"
    );

    let hboxes = hboxes_by_page(&text).remove(0);
    let [hbox] = &hboxes[..] else {
        panic!("one record: {hboxes:?}");
    };
    assert_eq!(hbox.x, sp(16.0 + 10.0), "{hbox:?}");
    assert!(hbox.y > sp(24.0 + 10.0), "{hbox:?}");
}

#[test]
fn test_compile_synctex_only_for_correct_output() {
    let root = GIT_ROOT.join("target/e2e/tinymist-cli");
    tinymist_std::fs::paths::temp_dir_in(root, |tmp| {
        let tmp = tmp.clean();
        let input = tmp.join("main.typ");
        std::fs::write(&input, "Hello\n").expect("should write the source");

        let synctex_of = |name: &str| tmp.join(name).with_extension("synctex.gz");
        let compile = |args: &[&str], name: &str| {
            let status = cli()
                .arg("compile")
                .args(args)
                .arg(&input)
                .arg(tmp.join(name))
                .status();
            status.expect("should run").success()
        };

        assert!(compile(&[], "plain.pdf"));
        assert!(
            !synctex_of("plain.pdf").exists(),
            "no file without the flag"
        );

        // Neither output can have a correct SyncTeX file, so they must not
        // silently go without one or get a wrong one.
        assert!(!compile(&["--synctex"], "image.png"));
        assert!(!synctex_of("image.png").exists());
        assert!(!compile(&["--synctex", "--pages", "1"], "subset.pdf"));
        assert!(!synctex_of("subset.pdf").exists());

        std::fs::write(&input, "#panic()\n").expect("should write the source");
        assert!(!compile(&["--synctex"], "broken.pdf"));
        assert!(
            !synctex_of("broken.pdf").exists(),
            "no file for a failed compilation"
        );

        Ok(())
    })
    .expect("test should succeed");
}

#[test]
fn test_compile_synctex_failure_keeps_pdf() {
    let root = GIT_ROOT.join("target/e2e/tinymist-cli");
    tinymist_std::fs::paths::temp_dir_in(root, |tmp| {
        let tmp = tmp.clean();
        let (input, out) = (tmp.join("main.typ"), tmp.join("main.pdf"));
        let synctex = out.with_extension("synctex.gz");
        let compile = || {
            let status = cli()
                .arg("compile")
                .arg("--synctex")
                .arg(&input)
                .arg(&out)
                .status();
            status.expect("should run").success()
        };

        std::fs::write(&input, "Old\n").expect("should write the source");
        assert!(compile());
        let old = std::fs::read(&out).expect("pdf should exist");

        // A directory in the way of the SyncTeX file makes the export fail,
        // and the PDF must not get ahead of its SyncTeX file.
        std::fs::write(&input, "New\n").expect("should write the source");
        std::fs::remove_file(&synctex).expect("should remove the synctex file");
        std::fs::create_dir(&synctex).expect("should create the directory");
        assert!(!compile());
        let new = std::fs::read(&out).expect("pdf should exist");
        assert!(new == old, "the old pdf should be kept");

        Ok(())
    })
    .expect("test should succeed");
}

#[test]
fn test_generate_script_keeps_synctex() {
    let root = GIT_ROOT.join("target/e2e/tinymist-cli");
    tinymist_std::fs::paths::temp_dir_in(root, |tmp| {
        let tmp = tmp.clean();
        std::fs::write(tmp.join("main.typ"), "Hello\n").expect("should write the source");

        let run = |args: &[&str]| cli().current_dir(&tmp).args(args).status();
        let compile = run(&["compile", "--save-lock", "--synctex", "main.typ"]);
        assert!(compile.expect("should run").success());
        assert!(run(&["generate-script", "bash"])
            .expect("should run")
            .success());

        let script = std::fs::read_to_string(tmp.join("build.sh")).expect("script should exist");
        assert!(
            script.contains("--synctex"),
            "script should keep the flag: {script}"
        );

        Ok(())
    })
    .expect("test should succeed");
}

#[test]
fn test_compile_synctex() {
    const INPUT_REL: &str = "tests/workspaces/book/main.typ";

    let cwd = GIT_ROOT.clone();
    let root = cwd.join("target/e2e/tinymist-cli");

    std::env::set_current_dir(&cwd).expect("should change current directory");
    tinymist_std::fs::paths::temp_dir_in(root, |tmp| {
        let out = tmp.clean().join("book.pdf");

        insta_cmd::assert_cmd_snapshot!(cli().arg("compile").arg("--synctex").arg(INPUT_REL).arg(&out), @"
        success: true
        exit_code: 0
        ----- stdout -----

        ----- stderr -----
        ");
        assert!(out.exists(), "pdf should exist: {out:?}");

        let text = read_synctex(&out.with_extension("synctex.gz"));

        // The header names every file that contributed text, with absolute
        // paths; main.typ only includes the chapters and has no text of its own.
        let header = text
            .lines()
            .take_while(|line| !line.starts_with("Content:"))
            .collect::<Vec<_>>()
            .join("\n")
            .replace(&*cwd.to_string_lossy(), "<root>")
            .replace('\\', "/");
        insta::assert_snapshot!(header, @"
        SyncTeX Version:1
        Input:1:<root>/tests/workspaces/book/chapters/chapter1.typ
        Input:2:<root>/tests/workspaces/book/chapters/chapter2.typ
        Output:pdf
        Magnification:1000
        Unit:1
        X Offset:0
        Y Offset:0
        ");

        // One page block with a page box and one hbox per text run; the
        // heading of chapter 1 is on line 2 of its file, the lorem text on
        // line 4.
        assert!(text.contains("\n{1\n[1,2:"), "page 1 should start with the page box");
        assert!(text.contains("\n}1\n"), "page 1 should be closed");
        let hboxes = text.lines().filter(|line| line.starts_with('(')).collect::<Vec<_>>();
        assert!(hboxes.len() >= 4, "expected text runs for two headings and two paragraphs, got {hboxes:?}");
        assert!(hboxes.iter().any(|line| line.starts_with("(1,2:")), "heading of chapter 1 on line 2");
        assert!(hboxes.iter().any(|line| line.starts_with("(1,4:")), "text of chapter 1 on line 4");
        assert!(hboxes.iter().any(|line| line.starts_with("(2,2:")), "heading of chapter 2 on line 2");
        assert!(text.contains("\nPostamble:\nCount:"), "postamble should carry a record count");

        Ok(())
    })
    .expect("test should succeed");
}

/// The script from `generate-script` recreates the output of the tasks in
/// `tinymist.lock`, and leaves the lock unchanged.
#[cfg(unix)]
#[test]
fn test_generate_script() {
    use std::process::Command;

    use crate::artifact::CLI;

    let root = GIT_ROOT.join("target/e2e/tinymist-cli");

    tinymist_std::fs::paths::temp_dir_in(root, |tmp| {
        let run = |cmd: &mut Command| {
            let out = cmd.current_dir(tmp).output().expect("should spawn");
            assert!(
                out.status.success(),
                "{cmd:?} failed:\n{}",
                String::from_utf8_lossy(&out.stderr)
            );
        };

        std::fs::write(tmp.join("main.typ"), "#set page(width: 1in, height: 1in)\n")?;
        // A dot in the file stem must survive the round trip through the lock.
        run(cli()
            .args(["compile", "--save-lock", "main.typ", "doc.v2.png"])
            .args(["--ppi", "72", "--when", "onSave"]));
        let lock = std::fs::read_to_string(tmp.join("tinymist.lock"))?;

        run(cli().args(["generate-script", "bash"]));
        std::fs::remove_file(tmp.join("doc.v2.png"))?;

        // The script calls `tinymist` from `PATH`.
        let path = std::env::var_os("PATH").unwrap_or_default();
        let dirs = std::iter::once(CLI.parent().expect("cli has a parent").to_path_buf())
            .chain(std::env::split_paths(&path));
        let path = std::env::join_paths(dirs).expect("should join PATH");
        run(Command::new("bash").arg("build.sh").env("PATH", path));

        // A PNG stores its width and height as big-endian `u32`s at byte 16.
        let png = std::fs::read(tmp.join("doc.v2.png"))?;
        assert_eq!(png[16..24], [0, 0, 0, 72, 0, 0, 0, 72]);
        assert_eq!(std::fs::read_to_string(tmp.join("tinymist.lock"))?, lock);

        Ok(())
    })
    .expect("test should succeed");
}
