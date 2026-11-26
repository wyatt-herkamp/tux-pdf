use tux_pdf_low::{
    dictionary,
    types::{Object, ObjectId, Stream},
};

use crate::{
    TuxPdfError,
    document::PdfResources,
    graphics::{
        LayerType, OperationWriter, PdfObject, PdfObjectType, primitives::ctm::CurTransMat,
        shapes::OutlineRect,
    },
};

/// A form `XObject`: content recorded once and drawn any number of times with
/// [`PdfForm`](crate::graphics::form::PdfForm).
///
/// Content is added with [`LayerType::add_to_layer`] and can use any font, image, or spot
/// color registered on the same document.
#[derive(Debug, PartialEq, Clone)]
pub struct FormXObject {
    /// The form's bounding box in form space. Content outside it is clipped.
    pub bbox: OutlineRect,
    /// Maps form space into the space of whatever draws the form. `None` means identity.
    pub matrix: Option<CurTransMat>,
    /// The form's content.
    pub operations: Vec<PdfObject>,
}
impl FormXObject {
    /// Creates an empty form with the given bounding box.
    pub fn new(bbox: OutlineRect) -> Self {
        Self {
            bbox,
            matrix: None,
            operations: Vec::new(),
        }
    }
    /// Builds the form's content stream, using `resources_id` as its `/Resources`.
    pub(crate) fn render(
        &self,
        resources: &PdfResources,
        resources_id: ObjectId,
    ) -> Result<Stream, TuxPdfError> {
        let mut writer = OperationWriter::with_capacity(self.operations.len());
        for operation in self.operations.iter().cloned() {
            operation.write(resources, &mut writer)?;
        }
        let mut dictionary = dictionary! {
            "Type" => Object::name("XObject"),
            "Subtype" => Object::name("Form"),
            "FormType" => 1i64,
            "BBox" => Object::from(self.bbox),
            "Resources" => Object::Reference(resources_id)
        };
        if let Some(matrix) = self.matrix {
            let matrix: Vec<Object> = matrix.into();
            dictionary.set("Matrix", Object::Array(matrix));
        }
        writer.into_stream(dictionary)
    }
}
impl LayerType for FormXObject {
    fn add_to_layer(&mut self, object: impl Into<PdfObject>) -> Result<(), TuxPdfError> {
        self.operations.push(object.into());
        Ok(())
    }
}
