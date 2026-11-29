use crate::model::*;

#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq)]
pub struct InitializeResult {
    pub capabilities: ServerCapabilities,
    #[serde(rename = "serverInfo")]
    pub server_info: ServerInfo,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq)]
pub struct WillSaveWaitUntilResult(pub Option<Box<[TextEdit]>>);

/// WARNING this implementation differs from the specification
///
/// result: Location | Location[] | LocationLink[] |null
/// partial result: Location[] | LocationLink[]
/// error: code and message set in case an exception happens during the declaration request.
///
#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq)]
#[serde(untagged)]
pub enum DeclarationResult {
    Location(Location),
    Locations(Box<[Location]>),
    LocationLink(Box<[LocationLink]>),
}

/// WARNING this implementation differs from the specification
///
/// result: Location | Location[] | LocationLink[] |null
/// partial result: Location[] | LocationLink[]
/// error: code and message set in case an exception happens during the declaration request.
///
#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq)]
#[serde(untagged)]
pub enum DefinitionResult {
    Location(Location),
    Locations(Box<[Location]>),
    LocationLink(Box<[LocationLink]>),
}

/// WARNING this implementation differs from the specification
///
/// result: Location | Location[] | LocationLink[] |null
/// partial result: Location[] | LocationLink[]
/// error: code and message set in case an exception happens during the declaration request.
///
#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq)]
#[serde(untagged)]
pub enum TypeDefinitionResult {
    Location(Location),
    Locations(Box<[Location]>),
    LocationLink(Box<[LocationLink]>),
}

/// WARNING this implementation differs from the specification
///
/// result: Location | Location[] | LocationLink[] |null
/// partial result: Location[] | LocationLink[]
/// error: code and message set in case an exception happens during the declaration request.
///
#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq)]
#[serde(untagged)]
pub enum ImplementationResult {
    Location(Location),
    Locations(Box<[Location]>),
    LocationLink(Box<[LocationLink]>),
}

/// WARNING this implementation differs from the specification
///
/// result: Location[] | null
/// partial result: Location[]
/// error: code and message set in case an exception happens during the reference request.
///
#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq)]
pub struct RefereneResult(pub Box<[Location]>);

#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq)]
pub struct CallHierarchyPrepareResult(pub Box<[CallHierarchyItem]>);

#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq)]
pub struct CallHierarchyIncomingCallResult(pub Box<[CallHierarchyIncomingCall]>);

#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq)]
pub struct CallHierarchyOutgoingCallsResult(pub Box<[CallHierarchyOutgoingCall]>);

#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq)]
pub struct TypeHeirarchyPrepareResult(pub Box<[TypeHierarchyItem]>);

/// WARNING this implementation differs from the specification
///
/// result: TypeHierarchyItem[] | null
/// partial result: TypeHierarchyItem[]
/// error: code and message set in case an exception happens during the ‘typeHierarchy/supertypes’ request
///
#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq)]
pub struct TypeHeirarchySuperTypesResult(pub Box<[TypeHierarchyItem]>);

/// WARNING this implementation differs from the specification
///
/// result: TypeHierarchyItem[] | null
/// partial result: TypeHierarchyItem[]
/// error: code and message set in case an exception happens during the ‘typeHierarchy/supertypes’ request
///
#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq)]
pub struct TypeHeirarchySubTypesResult(pub Box<[TypeHierarchyItem]>);

/// WARNING this implementation differs from the specification
///
/// - result: DocumentHighlight[] | null
/// - partial result: DocumentHighlight[]
/// - error: code and message set in case an exception happens during the document highlight request.
///
#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq)]
pub struct DocumentHighlightResult(pub Box<[DocumentHighlight]>);

/// WARNING this implementation differs from the specification
///
/// - result: DocumentLink[] | null.
/// - partial result: DocumentLink[]
/// - error: code and message set in case an exception happens during the document link request.///
///
#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq)]
pub struct DocumentLinkResult(pub Box<[DocumentLink]>);

#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq)]
pub struct HoverResult(pub Hover);

/// WARNING this implementation differs from the specification
///
/// - result: CodeLens[] | null defined as follows:
/// - partial result: CodeLens[]
/// - error: code and message set in case an exception happens during the code lens request.
#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq)]
pub struct CodeLensResult(pub Box<CodeLens>);
