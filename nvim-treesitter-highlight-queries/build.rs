const INCLUDED_NVIM_TREESITTER_LANGUAGES: &[&str] = &[
    "bash",
    "zsh",
    "c",
    "make",
    "c_sharp",
    "clojure",
    "commonlisp",
    "cpp",
    "css",
    "csv",
    "scss",
    "devicetree",
    "diff",
    "dockerfile",
    "dune",
    "ecma",
    "elixir",
    "fish",
    "fsharp",
    "git_config",
    "git_rebase",
    "gitattributes",
    "gherkin",
    "gitcommit",
    "gitignore",
    "gleam",
    "go",
    "gnuplot",
    "graphql",
    "hare",
    "haskell",
    "hcl",
    "heex",
    "html",
    "html_tags",
    "idris",
    "java",
    "javascript",
    "qmljs",
    "qmldir",
    "json",
    "jsx",
    "julia",
    "janet_simple",
    "just",
    "latex",
    "ki_quickfix",
    "lua",
    "markdown",
    "nix",
    "ocaml",
    "ocaml_interface",
    "odin",
    "php",
    "php_only",
    "python",
    "perl",
    "racket",
    "rescript",
    "roc",
    "ruby",
    "rust",
    "scala",
    "scheme",
    "sql",
    "svelte",
    "swift",
    "toml",
    "tsq",
    "tsv",
    "tsx",
    "typescript",
    "typst",
    "unison",
    "xml",
    "yaml",
    "kdl",
    "zig",
    "jj description",
    "glsl",
    "wit",
];

const MISSING_NVIM_HIGHLIGHTS: &[&str] = &[
    "dune",
    "ki_quickfix",
    "tsq",
    "jj description",
    "gnuplot",
    "qml",
    "gherkin",
];

fn main() {
    let compiled_highlight_query_path = std::path::PathBuf::from(
        std::env::var_os("OUT_DIR").expect("Cargo didn't give us an OUT_DIR?"),
    )
    .join("compiled_highlight_queries.bin");

    // Format is lang={query}, null-separated
    let data = INCLUDED_NVIM_TREESITTER_LANGUAGES
        .iter()
        .map(|lang| {
            let path = format!("queries/{lang}-highlights.scm");
            let content =
                std::fs::read_to_string(path.clone()).unwrap_or_else(|e| match e.kind() {
                    std::io::ErrorKind::NotFound => {
                        assert!(
                            MISSING_NVIM_HIGHLIGHTS.contains(lang),
                            "Non-whitelisted language {lang} has no nvim-treesitter highlight query!",
                        );
                        String::new()
                    }
                    _ => panic!("Got error {e:?} when opening highlight query for {lang}"),
                });
            format!("{lang}={content}")
        })
        .collect::<Vec<_>>()
        .join("\0");

    // 6 is the default compression level and a good compromise.
    let compressed_data = miniz_oxide::deflate::compress_to_vec(data.as_bytes(), 6);

    std::fs::write(compiled_highlight_query_path, compressed_data)
        .expect("Failed to write compiled theme contents");
}
