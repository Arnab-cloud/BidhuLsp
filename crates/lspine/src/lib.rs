mod error;
pub mod model;
mod runner;
pub mod transport;

pub use error::*;
pub use model::*;
pub use runner::*;
pub use transport::*;

pub trait LanguageServer {
    fn initialize(
        &mut self,
        params: &InitializeRequestParams,
    ) -> Result<InitializeResult, LSPError>;

    fn shutdown(&mut self) -> Result<(), LSPError>;

    fn notification(&mut self, _method: &str) {}

    // TODO: client/registerCapability
    // TODO: client/unregisterCapability

    // Document Syncronization
    //

    fn did_open_text_docuement(&mut self, _params: DidOpenTextDocumentParams) {
        self.notification("textDocument/didOpen");
    }

    fn did_change_text_docuement(&mut self, _params: DidChangeTextDocumentParams) {
        self.notification("textDocument/didChange");
    }

    fn will_save_text_docuement(&mut self, _params: WillSaveTextDocumentParams) {
        self.notification("textDocument/willSave");
    }

    fn will_save_wait_until_text_document(
        &mut self,
        _params: &WillSaveTextDocumentParams,
    ) -> Result<WillSaveWaitUntilResult, LSPError> {
        Ok(WillSaveWaitUntilResult(None))
    }

    fn did_save_text_docuement(&mut self, _params: DidSaveTextDocumentParams) {
        self.notification("textDocument/didSave");
    }

    fn did_close_text_docuement(&mut self, _params: DidCloseTextDocumentParams) {
        self.notification("textDocument/didClose");
    }

    // Language Features
    //

    fn go_to_declaration(
        &mut self,
        _params: DeclarationParams,
    ) -> Result<Option<DeclarationResult>, LSPError> {
        Ok(None)
    }

    fn go_to_definition(
        &mut self,
        _params: DefinitionParams,
    ) -> Result<Option<DefinitionResult>, LSPError> {
        Ok(None)
    }

    fn go_to_type_definition(
        &mut self,
        _params: TypeDefinitionParams,
    ) -> Result<Option<TypeDefinitionResult>, LSPError> {
        Ok(None)
    }

    fn go_to_implementation(
        &mut self,
        _params: ImplementationParams,
    ) -> Result<Option<ImplementationResult>, LSPError> {
        Ok(None)
    }

    fn find_references(
        &mut self,
        _params: ReferenceParams,
    ) -> Result<Option<RefereneResult>, LSPError> {
        Ok(None)
    }

    fn prepare_call_hierarchy(
        &mut self,
        _params: CallHierarchyPrepareParams,
    ) -> Result<Option<CallHierarchyPrepareResult>, LSPError> {
        Ok(None)
    }

    fn call_hierarchy_incoming_calls(
        &mut self,
        _params: CallHierarchyIncomingCallsParams,
    ) -> Result<Option<CallHierarchyIncomingCallResult>, LSPError> {
        Ok(None)
    }

    fn call_hierarchy_outgoing_calls(
        &mut self,
        _params: CallHierarchyOutgoingCallsParams,
    ) -> Result<Option<CallHierarchyIncomingCallResult>, LSPError> {
        Ok(None)
    }

    fn prepare_type_hierarchy(
        &mut self,
        _params: TypeHierarchyPrepareParams,
    ) -> Result<Option<TypeHeirarchyPrepareResult>, LSPError> {
        Ok(None)
    }

    fn type_hierarchy_super_types(
        &mut self,
        _params: TypeHierarchySuperTypesParams,
    ) -> Result<Option<TypeHeirarchyPrepareResult>, LSPError> {
        Ok(None)
    }

    fn type_hierarchy_sub_types(
        &mut self,
        _params: TypeHierarchySubTypesParams,
    ) -> Result<Option<TypeHeirarchySubTypesResult>, LSPError> {
        Ok(None)
    }

    fn document_hightlight(
        &mut self,
        _params: DocumentHighlightParams,
    ) -> Result<Option<DocumentHighlightResult>, LSPError> {
        Ok(None)
    }

    fn document_link(
        &mut self,
        _params: DocumentLinkParams,
    ) -> Result<Option<DocumentLinkResult>, LSPError> {
        Ok(None)
    }

    fn document_link_resove(&mut self, _params: DocumentLink) -> Result<DocumentLink, LSPError> {
        Ok(DocumentLink {
            data: None,
            range: Range {
                ..Default::default()
            },
            target: None,
            tooltip: None,
        })
    }

    fn hover(&mut self, _params: HoverParams) -> Result<Option<HoverResult>, LSPError> {
        Ok(None)
    }

    fn code_lens(&mut self, _params: CodeLensParams) -> Result<Option<CodeLensResult>, LSPError> {
        Ok(None)
    }

    // Workspace Features
    //

    fn did_rename_files_workspace(&mut self, _params: RenameFilesParams) {
        self.notification("workspace/didRenameFiles");
    }
}
