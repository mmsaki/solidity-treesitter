use std::fs;
use std::io;

fn main() {
    let _ = tree_sitter_solidity::LANGUAGE;
    let node_types = tree_sitter_solidity::NODE_TYPES;
    let _ = writefile("node_types", node_types);
    let tagq = tree_sitter_solidity::TAGS_QUERY;
    let _ = writefile("tagq", tagq);
    let highlightq = tree_sitter_solidity::HIGHLIGHT_QUERY;
    let _ = writefile("highlightq", highlightq);
    let localsq = tree_sitter_solidity::LOCALS_QUERY;
    let _ = writefile("localsq", localsq);
}

fn writefile(filename: &str, content: &str) -> io::Result<()> {
    let file_path = filename;

    fs::write(file_path, content)?;

    println!("Content written to {file_path}");
    Ok(())
}
