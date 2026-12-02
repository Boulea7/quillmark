//! What only the Typst backend offers, as free functions over an [`Engine`], so
//! `Engine` carries only what every backend does.

use crate::{CalendarDate, Document, Engine, Quill, RenderError};

/// The files Typst's own tooling needs to compile `quill`'s plate against
/// `doc`'s data on `today`, with `engine`'s font library in `fonts/`
/// ([`quillmark_typst::workspace::workspace`]). Under `standalone` the quill's
/// own files are laid beside them, so the directory compiles with Typst alone
/// ([`quillmark_typst::workspace::standalone`]).
pub fn workspace(
    engine: &Engine,
    quill: &Quill,
    doc: &Document,
    today: CalendarDate,
    standalone: bool,
) -> Result<quillmark_typst::workspace::Workspace, RenderError> {
    let data = quill.compile_checked(doc, today)?;
    if standalone {
        quillmark_typst::workspace::standalone(quill, &data, engine.font_library())
    } else {
        quillmark_typst::workspace::workspace(quill, &data, engine.font_library())
    }
}
