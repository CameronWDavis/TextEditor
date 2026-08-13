mod editor;
use editor::Editor
use crossterm::terminal::disable_raw_mode;


fn main() {
    let editor = Editor::default();

    editor.run();
}
