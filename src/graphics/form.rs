use crate::{
    TuxPdfError,
    document::{PdfResources, ResourceNotRegistered, XObjectId, XObjectRef},
    graphics::{
        OperationKeys, OperationWriter, PdfObject, PdfObjectType, primitives::ctm::CurTransMat,
    },
};

/// Draws a registered [`FormXObject`](crate::document::FormXObject).
#[derive(Debug, Clone, PartialEq)]
pub struct PdfForm {
    /// The registered form to draw.
    pub form: XObjectId,
    /// Transform applied before drawing, for example a [`CurTransMat::Position`].
    pub transform: CurTransMat,
}
impl PdfForm {
    /// Draws the form with no transform, so form space matches the page.
    pub fn new(form: XObjectId) -> Self {
        Self {
            form,
            transform: CurTransMat::Identity,
        }
    }
    /// Sets the transform applied before drawing.
    pub fn with_transform(mut self, transform: CurTransMat) -> Self {
        self.transform = transform;
        self
    }
}
impl PdfObjectType for PdfForm {
    fn write(
        self,
        resources: &PdfResources,
        writer: &mut OperationWriter,
    ) -> Result<(), TuxPdfError> {
        match resources.xobjects.get_xobject(&self.form) {
            Some(XObjectRef::Form(_)) => {}
            Some(_) => return Err(TuxPdfError::InvalidReference("Form")),
            None => return Err(ResourceNotRegistered::from(self.form).into()),
        }
        writer.save_graphics_state();
        self.transform.write(resources, writer)?;
        writer.add_operation(OperationKeys::PaintXObject, vec![self.form.into()]);
        writer.restore_graphics_state();
        Ok(())
    }
}
impl From<PdfForm> for PdfObject {
    fn from(form: PdfForm) -> Self {
        Self::Form(form)
    }
}
