mod request_params;
mod results;
pub use request_params::*;
pub use results::*;

use crate::error::LSPError;

pub type RequestId = serde_json::Value;
pub type DocumentUri = String;

#[derive(serde::Deserialize, Debug)]
pub struct Envelope {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<RequestId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub method: Option<String>,
    #[serde(default)]
    pub params: serde_json::Value,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq)]
pub enum Message {
    Request {
        id: RequestId,
        method: String,
        params: serde_json::Value,
    },
    Response {
        id: RequestId,
    },
    Notification {
        method: String,
        params: serde_json::Value,
    },
}

impl Envelope {
    pub fn classify(self) -> Result<Message, LSPError> {
        match (self.id, self.method) {
            (Some(id), Some(method)) => Ok(Message::Request {
                id,
                method,
                params: self.params,
            }),
            (Some(id), None) => Ok(Message::Response { id }),
            (None, Some(method)) => Ok(Message::Notification {
                method,
                params: self.params,
            }),
            (None, None) => Err(LSPError::Protocol(
                "message has neither id nor method".into(),
            )),
        }
    }
}

#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq)]
pub struct ClientInfo {
    pub name: String,
    pub version: String,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq)]
pub struct ServerCapabilities {
    #[serde(rename = "hoverProvider")]
    pub hover_provider: bool,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq)]
pub struct ServerInfo {
    pub name: String,
    pub version: String,
}

/// Represents a location inside a resource, such as a line inside a text file.
#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq)]
pub struct Location {
    pub uri: DocumentUri,
    pub range: Range,
}

/// Represents a link between a source and a target location.
#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LocationLink {
    /// Span of the origin of this link.
    ///
    /// Used as the underlined span for mouse interaction. Defaults to the word
    /// range at the mouse position.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub origin_selection_range: Option<Range>,

    /// The target resource identifier of this link.
    pub target_uri: DocumentUri,

    /// The full target range of this link. If the target is, for example, a
    /// symbol, then the target range is the range enclosing this symbol not
    /// including leading/trailing whitespace but everything else like comments.
    /// This information is typically used to highlight the range in the editor.
    pub target_range: Range,

    /// The range that should be selected and revealed when this link is being
    /// followed, e.g., the name of a function. Must be contained by the
    /// `targetRange`. See also `DocumentSymbol#range`
    pub target_selection_range: Range,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq)]
pub struct TextDocumentItem {
    /// The text document's URI.
    pub uri: DocumentUri,

    /// The text document's language identifier.
    #[serde(rename = "languageId")]
    pub language_id: String,

    /// The version number of this document (it will increase after each
    /// change, including undo/redo).
    pub version: i32,

    /// The content of the opened text document.
    pub text: String,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq)]
pub struct TextDocumentIdentifier {
    /// The text document's URI.
    pub uri: DocumentUri,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq)]
pub struct VersionedTextDocumentIdentifier {
    /// The text document's URI.
    pub uri: DocumentUri,

    /// The version number of this document.
    ///
    /// The version number of a document will increase after each change,
    /// including undo/redo. The number doesn't need to be consecutive.
    pub version: i32,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq)]
/// An event describing a change to a text document. If only a text is provided
/// it is considered to be the full content of the document.
pub enum TextDocumentContentChangeEvent {
    TextDocumentContentChangePartial {
        /// The range of the document that changed.
        range: Range,

        /// The optional length of the range that got replaced.
        ///
        /// @deprecated use range instead.
        #[serde(rename = "rangeLength")]
        #[serde(skip_serializing_if = "Option::is_none")]
        range_length: Option<u32>,

        /// The new text for the provided range.
        text: String,
    },
    TextDocumentContentChangeWholeDocument {
        /// The new text of the whole document.
        text: String,
    },
}

#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq, Eq, Clone, Hash, Default)]
pub struct Range {
    /// The range's start position.
    pub start: Position,

    /// The range's end position.
    pub end: Position,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq, Clone, Eq, Hash, Default)]
pub struct Position {
    /// Line position in a document (zero-based).
    pub line: u32,

    /// Character offset on a line in a document (zero-based). The meaning of this
    /// offset is determined by the negotiated `PositionEncodingKind`.
    ///
    /// If the character value is greater than the line length it defaults back
    /// to the line length.
    pub character: u32,
}

/// Represents reasons why a text document is sav
#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq)]
pub enum TextDocumentSaveReason {
    /// Manually triggered, e.g. by the user pressing save, by starting
    /// debugging, or by an API call.
    Manual = 1,

    /// Automatic after a delay.
    AfterDelay = 2,

    /// When the editor lost focus.
    FocusOut = 3,
}

/// A textual edit applicable to a text document.
#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq)]
pub struct TextEdit {
    /// The range of the text document to be manipulated. To insert
    /// text into a document, create a range where start === end.
    pub range: Range,

    /// The string to be inserted. For delete operations, use an
    /// empty string.
    #[serde(rename = "newText")]
    pub new_text: String,
}

/// Represents information on a file/folder rename.
///
/// @since 3.16.0
#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq)]
pub struct FileRename {
    /// A file:// URI for the original location of the file/folder being renamed.
    #[serde(rename = "oldUri")]
    pub old_uri: String,

    /// A file:// URI for the new location of the file/folder being renamed.
    #[serde(rename = "newUri")]
    pub new_uri: String,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq)]
pub struct TextDocumentPositionParams {
    /// The text document.
    #[serde(rename = "textDocument")]
    pub text_document: TextDocumentIdentifier,

    /// The position inside the text document.
    pub position: Position,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq)]
pub struct WorkDoneProgressParams {
    /// An optional token that a server can use to report work done progress.
    #[serde(rename = "workDoneToken")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub work_done_token: Option<ProgressToken>,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq)]
pub struct PartialResultParams {
    /// An optional token that a server can use to report partial results (e.g.
    /// streaming) to the client.
    #[serde(rename = "partialResultToken")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub partial_result_token: Option<ProgressToken>,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq, Hash)]
#[serde(untagged)]
pub enum ProgressToken {
    Integer(i64),
    String(String),
}

impl From<i64> for ProgressToken {
    fn from(value: i64) -> Self {
        Self::Integer(value)
    }
}

impl From<String> for ProgressToken {
    fn from(value: String) -> Self {
        Self::String(value)
    }
}

impl From<&str> for ProgressToken {
    fn from(value: &str) -> Self {
        Self::String(value.to_owned())
    }
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub struct RefereneContext {
    /// Include the declaration of the current symbol.
    pub include_declaration: bool,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub struct CallHierarchyItem {
    /// The name of this item.
    pub name: String,

    /// The kind of this item.
    pub kind: SymbolKind,

    /// Tags for this item.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Box<[SymbolTag]>>,

    /// More detail for this item, e.g. the signature of a function.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,

    /// The resource identifier of this item.
    pub uri: DocumentUri,

    /// The range enclosing this symbol not including leading/trailing whitespace
    /// but everything else, e.g. comments and code.
    pub range: Range,

    /// The range that should be selected and revealed when this symbol is being
    /// picked, e.g. the name of a function. Must be contained by the
    /// [`range`](#CallHierarchyItem.range).
    pub selection_range: Range,

    /// A data entry field that is preserved between a call hierarchy prepare and
    /// incoming calls or outgoing calls requests.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<LSPAny>,
}

/// A symbol kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize, Hash)]
pub struct SymbolKind(pub u32);

impl SymbolKind {
    pub const FILE: Self = Self(1);
    pub const MODULE: Self = Self(2);
    pub const NAMESPACE: Self = Self(3);
    pub const PACKAGE: Self = Self(4);
    pub const CLASS: Self = Self(5);
    pub const METHOD: Self = Self(6);
    pub const PROPERTY: Self = Self(7);
    pub const FIELD: Self = Self(8);
    pub const CONSTRUCTOR: Self = Self(9);
    pub const ENUM: Self = Self(10);
    pub const INTERFACE: Self = Self(11);
    pub const FUNCTION: Self = Self(12);
    pub const VARIABLE: Self = Self(13);
    pub const CONSTANT: Self = Self(14);
    pub const STRING: Self = Self(15);
    pub const NUMBER: Self = Self(16);
    pub const BOOLEAN: Self = Self(17);
    pub const ARRAY: Self = Self(18);
    pub const OBJECT: Self = Self(19);
    pub const KEY: Self = Self(20);
    pub const NULL: Self = Self(21);
    pub const ENUMMEMBER: Self = Self(22);
    pub const STRUCT: Self = Self(23);
    pub const EVENT: Self = Self(24);
    pub const OPERATOR: Self = Self(25);
    pub const TYPEPARAMETER: Self = Self(26);
}

/// Symbol tags are extra annotations that tweak the rendering of a symbol.
///
/// @since 3.16
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize, Hash)]
pub struct SymbolTag(pub u32);

impl SymbolTag {
    /// Render a symbol as obsolete, usually using a strike-out.
    pub const DEPRECATED: Self = Self(1);
}

type LSPAny = serde_json::Value;

#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CallHierarchyIncomingCall {
    /// The item that makes the call.
    from: CallHierarchyItem,

    /// The ranges at which the calls appear. This is relative to the caller
    /// denoted by [`this.from`](#CallHierarchyIncomingCall.from).
    from_ranges: Box<[Range]>,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CallHierarchyOutgoingCall {
    /// The item that is called.
    to: CallHierarchyItem,

    /// The range at which this item is called. This is the range relative to
    /// the caller, e.g., the item passed to `callHierarchy/outgoingCalls` request.
    from_ranges: Box<[Range]>,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub struct TypeHierarchyItem {
    /// The name of this item.
    pub name: String,

    /// The kind of this item.
    pub kind: SymbolKind,

    /// Tags for this item.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Box<[SymbolTag]>>,

    /// More detail for this item, e.g. the signature of a function.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,

    /// The resource identifier of this item.
    pub uri: DocumentUri,

    /// The range enclosing this symbol not including leading/trailing whitespace
    /// but everything else, e.g. comments and code.
    pub range: Range,

    /// The range that should be selected and revealed when this symbol is being
    /// picked, e.g. the name of a function. Must be contained by the
    /// [`range`](#TypeHierarchyItem.range).
    pub selection_range: Range,

    /// A data entry field that is preserved between a type hierarchy prepare and
    /// supertypes or subtypes requests. It could also be used to identify the
    /// type hierarchy in the server, helping improve the performance on
    /// resolving supertypes and subtypes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<LSPAny>,
}

/// A document highlight is a range inside a text document which deserves
/// special attention. Usually a document highlight is visualized by changing
/// the background color of its range.
///
#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq)]
pub struct DocumentHighlight {
    /// The range this highlight applies to.
    pub range: Range,

    /// The highlight kind, default is DocumentHighlightKind.Text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<DocumentHighlightKind>,
}

/// A document highlight kind.
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub struct DocumentHighlightKind(u32);

impl DocumentHighlightKind {
    /// A textual occurrence.
    pub const TEXT: Self = Self(1);

    /// Read-access of a symbol, like reading a variable.
    pub const READ: Self = Self(2);

    /// Write-access of a symbol, like writing to a variable.
    pub const WRITE: Self = Self(3);
}

/// A document link is a range in a text document that links to an internal or
/// external resource, like another text document or a web site.
#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DocumentLink {
    /// The range this link applies to.
    pub range: Range,

    /// The URI this link points to. If missing, a resolve request is sent later.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<URI>,

    /// The tooltip text when you hover over this link.
    ///
    /// If a tooltip is provided, it will be displayed in a string that includes
    /// instructions on how to trigger the link, such as `{0} (ctrl + click)`.
    /// The specific instructions vary depending on OS, user settings, and
    /// localization.
    ///
    /// @since 3.15.0
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tooltip: Option<String>,

    /// A data entry field that is preserved on a document link between a
    /// DocumentLinkRequest and a DocumentLinkResolveRequest.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<LSPAny>,
}

type URI = String;

/// The result of a hover request.
#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Hover {
    /// The hover's content.
    pub contents: HoverContents,

    /// An optional range is a range inside a text document
    /// that is used to visualize a hover, e.g. by changing the background color.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub range: Option<Range>,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq)]
#[serde(untagged)]
pub enum HoverContents {
    Text(MarkedString),
    TextArray(Box<[MarkedString]>),
    MarkUp(MarkupContent),
}

/// MarkedString can be used to render human readable text. It is either a
/// markdown string or a code-block that provides a language and a code snippet.
/// The language identifier is semantically equal to the optional language
/// identifier in fenced code blocks in GitHub issues.
///
/// The pair of a language and a value is an equivalent to markdown:
/// ```${language}
/// ${value}
/// ```
///
/// Note that markdown strings will be sanitized - that means html will be
/// escaped.
///
/// @deprecated use MarkupContent instead.
#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq)]
#[serde(untagged)]
pub enum MarkedString {
    PlainText(String),
    Markdown { language: String, value: String },
}

/// A `MarkupContent` literal represents a string value whose content is
/// interpreted based on its kind flag. Currently, the protocol supports
/// `plaintext` and `markdown` as markup kinds.
///
/// If the kind is `markdown` then the value can contain fenced code blocks like
/// in GitHub issues.
///
/// Here is an example how such a string can be constructed using
/// JavaScript / TypeScript:
/// ```typescript
/// let markdown: MarkdownContent = {
/// 	kind: MarkupKind.Markdown,
/// 	value: [
/// 		'# Header',
/// 		'Some text',
/// 		'```typescript',
/// 		'someCode();',
/// 		'```'
/// 	].join('\n')
/// };
/// ```
///
/// *Please Note* that clients might sanitize the returned markdown. A client
/// could decide to remove HTML from the markdown to avoid script execution.
#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq)]
pub struct MarkupContent {
    /// The type of the Markup.
    pub kind: MarkupKind,

    /// The content itself.
    pub value: String,
}

/// Describes the content type that a client supports in various
/// result literals like `Hover`, `ParameterInfo` or `CompletionItem`.
///
/// Please note that `MarkupKinds` must not start with a `$`. These kinds
/// are reserved for internal usage.
#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum MarkupKind {
    /// Plain text is supported as a content format.
    PlainText,

    /// Markdown is supported as a content format.
    Markdown,
}

/// A code lens represents a command that should be shown along with
/// source text, like the number of references, a way to run tests, etc.
///
/// A code lens is _unresolved_ when no command is associated to it. For
/// performance reasons the creation of a code lens and resolving should be done
/// in two stages.
#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq)]
pub struct CodeLens {
    /// The range in which this code lens is valid. Should only span a single
    /// line.
    range: Range,

    /// The command this code lens represents.
    #[serde(skip_serializing_if = "Option::is_none")]
    command: Option<Command>,

    /// A data entry field that is preserved on a code lens item between
    /// a code lens and a code lens resolve request.
    #[serde(skip_serializing_if = "Option::is_none")]
    data: Option<LSPAny>,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq)]
pub struct Command {
    /// Title of the command, like `save`.
    pub title: String,

    /// An optional tooltip.
    ///
    /// @since 3.18.0
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tooltip: Option<String>,

    /// The identifier of the actual command handler.
    pub command: String,

    /// Arguments that the command handler should be
    /// invoked with.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arguments: Option<Box<[LSPAny]>>,
}
