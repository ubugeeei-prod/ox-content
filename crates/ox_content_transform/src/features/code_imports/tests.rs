use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use super::{resolve, transform};
use crate::CodeImportOptions;

struct TempRoot {
    path: PathBuf,
}

impl TempRoot {
    fn new(label: &str) -> Self {
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let path = std::env::temp_dir()
            .join(format!("ox-content-code-imports-{label}-{}-{nanos}", std::process::id()));
        fs::create_dir_all(&path).unwrap();
        Self { path }
    }

    fn write(&self, rel: &str, contents: &str) {
        fs::write(self.path.join(rel), contents).unwrap();
    }

    fn run(&self, source: &str) -> (String, Vec<String>) {
        let options = resolve(
            Some(&CodeImportOptions {
                enabled: Some(true),
                root_dir: Some(self.path.to_string_lossy().into_owned()),
            }),
            None,
        )
        .unwrap();
        let mut errors = Vec::new();
        let out = transform(source, &options, &mut errors);
        (out, errors)
    }
}

impl Drop for TempRoot {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

#[test]
fn imports_a_file_into_a_fenced_block() {
    let root = TempRoot::new("plain");
    root.write("a.ts", "export const a = 1;\n");
    let (out, errors) = root.run("Intro\n\n<<< @/a.ts\n");
    assert!(errors.is_empty(), "{errors:?}");
    assert_eq!(out, "Intro\n\n```ts\nexport const a = 1;\n```\n");
}

#[test]
fn leaves_directives_inside_fenced_code_alone() {
    let root = TempRoot::new("fenced");
    root.write("a.ts", "export const a = 1;\n");
    for source in [
        "````md\n<<< @/a.ts\n````\n",
        "~~~diff\n<<<<<<< HEAD\nours\n=======\ntheirs\n>>>>>>> main\n~~~\n",
    ] {
        let (out, errors) = root.run(source);
        assert!(errors.is_empty(), "{source}: {errors:?}");
        assert_eq!(out, source);
    }
    // An import after the fence closes still works.
    let (out, _) = root.run("```md\n<<< @/a.ts\n```\n<<< @/a.ts\n");
    assert_eq!(out, "```md\n<<< @/a.ts\n```\n```ts\nexport const a = 1;\n```\n");
}

#[test]
fn inline_code_span_line_does_not_open_a_fence() {
    let root = TempRoot::new("inline-span");
    root.write("a.ts", "export const a = 1;\n");
    let (out, errors) = root.run("```example```\n<<< @/a.ts\n");
    assert!(errors.is_empty(), "{errors:?}");
    assert_eq!(out, "```example```\n```ts\nexport const a = 1;\n```\n");
}

#[test]
fn ignores_conflict_markers_outside_fences() {
    let root = TempRoot::new("conflict");
    let source = "<<<<<<< HEAD\n";
    let (out, errors) = root.run(source);
    assert!(errors.is_empty(), "{errors:?}");
    assert_eq!(out, source);
}

#[test]
fn fence_outlasts_backtick_runs_in_the_imported_file() {
    let root = TempRoot::new("long-fence");
    root.write("guide.md", "# Guide\n\n```ts\nconst a = 1;\n```\n\nAfter\n");
    let (out, errors) = root.run("<<< @/guide.md\n");
    assert!(errors.is_empty(), "{errors:?}");
    assert_eq!(out, "````md\n# Guide\n\n```ts\nconst a = 1;\n```\n\nAfter\n````\n");
}
