//! The PDF document, its metadata, and the resources its pages share.
//!
//! [`PdfDocument`] is the entry point. Fonts, images, and layers are registered on
//! [`PdfDocument::resources`], which hands back references that page content uses.
pub mod conformance;
mod meta;
mod resources;

use std::{
    collections::{BTreeMap, HashSet},
    io::Write,
    mem,
};

use crate::{
    TuxPdfError, TuxPdfResult,
    document::emoji_rasterizer,
    forms::write::FieldWriter,
    graphics::{OperationWriter, PdfObject, PdfObjectType},
    page::PdfPage,
};
pub use meta::*;
pub use resources::*;
use tux_pdf_low::{
    document::PdfDocumentWriter,
    types::{Dictionary, Object, ObjectId, ReferenceOrObject},
};
use types::{
    AcroFormDictionary, OptionalContentProperties, Page, PagesObject, PdfDirectoryType, Resources,
};
pub mod types;
/// A PDF document being built.
///
/// Register fonts and images on [`resources`](Self::resources), add pages with
/// [`add_page`](Self::add_page), then write the result with [`save_to`](Self::save_to).
///
/// ```
/// use tux_pdf::document::{BuiltinFont, PdfDocument};
///
/// let mut doc = PdfDocument::new("Invoice");
/// doc.metadata.info.author = Some("Accounting".to_string());
/// let helvetica = doc.font_map().register_builtin_font(BuiltinFont::Helvetica);
/// ```
pub struct PdfDocument {
    /// Metadata about the document (author, info, XMP metadata, etc.)
    pub metadata: PdfMetadata,
    /// Resources shared between pages, such as fonts, `XObjects`, images, forms, ICC profiles, etc.
    pub resources: PdfResources,
    /// Page contents
    pages: Vec<PdfPage>,
}
impl AsRef<PdfResources> for PdfDocument {
    fn as_ref(&self) -> &PdfResources {
        &self.resources
    }
}
impl AsRef<PdfFontMap> for PdfDocument {
    fn as_ref(&self) -> &PdfFontMap {
        &self.resources.fonts
    }
}
impl PdfDocument {
    /// Creates an empty document. `name` becomes the document title in its metadata.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            metadata: PdfMetadata {
                info: PdfDocumentInfo {
                    document_title: name.into(),
                    ..Default::default()
                },
                ..Default::default()
            },
            resources: PdfResources::default(),
            pages: Vec::new(),
        }
    }
    /// Makes generated resource IDs reproducible.
    ///
    /// Resource names (fonts, layers, `XObjects`, spot colors) are normally random. With a seed,
    /// building the same document twice produces byte-identical output, which is useful for
    /// snapshot tests. Call this before registering any resources.
    pub fn set_deterministic_seed(&mut self, seed: u64) {
        let resources = &self.resources;
        resources.fonts.id_rng.seed(seed);
        resources.xobjects.id_rng.seed(seed.wrapping_add(1));
        resources.layers.id_rng.seed(seed.wrapping_add(2));
        resources.spot_colors.id_rng.seed(seed.wrapping_add(3));
        resources.graphics_states.id_rng.seed(seed.wrapping_add(4));
    }
    /// Shortcut for `&mut self.resources.fonts`, used to register fonts.
    pub fn font_map(&mut self) -> &mut PdfFontMap {
        &mut self.resources.fonts
    }

    /// Registers an `XObject` (such as an image) and returns the ID that page content uses to
    /// reference it.
    pub fn add_xobject<T>(&mut self, xobject: T) -> XObjectId
    where
        T: Into<XObject>,
    {
        self.resources.xobjects.add_xobject(xobject.into())
    }
    /// Registers a spot color and returns the ID that [`SpotColor`] uses to reference it.
    ///
    /// [`SpotColor`]: crate::graphics::color::SpotColor
    pub fn add_spot_color(&mut self, definition: SpotColorDefinition) -> SpotColorId {
        self.resources.spot_colors.add_spot_color(definition)
    }
    /// Registers a graphics state, such as an opacity, and returns its ID.
    ///
    /// Registering an identical state again returns the existing ID.
    pub fn add_graphics_state(&mut self, state: ExtGraphicsState) -> ExtGraphicsStateId {
        self.resources.graphics_states.add_graphics_state(state)
    }
    /// Sets how color emoji fonts are rendered in the PDF.
    ///
    /// By default, emoji fonts are embedded as-is (`EmbedFont`), which depends on
    /// PDF viewer support. Use `EmojiRenderMode::rasterize()` to convert emoji glyphs
    /// to images for maximum compatibility.
    pub fn set_emoji_render_mode(&mut self, mode: EmojiRenderMode) {
        self.resources.emoji_render_mode = mode;
    }
    /// Saves the PDF document to a writer
    ///
    /// # Errors
    /// Returns an error if page content references a resource that was not registered on this
    /// document, if emoji rasterization fails, or if writing to `writer` fails.
    pub fn save_to<W: Write>(self, writer: &mut W) -> TuxPdfResult<()> {
        let document = self.write_into_pdf_document_writer()?;
        document.save(writer)?;
        Ok(())
    }
    /// Saves the PDF document to a [`PdfDocumentWriter`]
    ///
    /// This is useful if you want to manipulate the document further before saving it to a file
    ///
    /// # Errors
    /// Returns an error if page content references a resource (such as a layer) that was not
    /// registered on this document, or if emoji rasterization or stream encoding fails.
    pub fn write_into_pdf_document_writer(mut self) -> TuxPdfResult<PdfDocumentWriter> {
        // Note to future developers: This function requires a very specific order of operations.
        // When writing pages they require the XObjects and Fonts to still be in the resources map
        // Layers can be immeidately removed from resources as nothing else will access them from the resources map

        // Pre-rasterize emoji glyphs if RasterizeToImage mode is active.
        // Must happen before pages are written so XObjects are available.
        self.prepare_emoji_resources()?;
        self.prepare_form_fields()?;

        let mut writer = DocumentWriter::default();
        {
            let info_dict: Dictionary = self.metadata.info.into();
            let info_dict_id = writer.insert_object(info_dict.into());
            writer.info_dict = Some(info_dict_id);
        }
        writer.catalog_extras = Some(self.metadata.catalog_info);
        // Take the layers from resources and create the layers in the writer
        // The pages should not access the layers after this point so it should be fine to take them and leave the resources empty
        for (layer_id, layer) in std::mem::take(&mut self.resources.layers.map).into_iter() {
            let optional_content_group = layer.create_ocg_dictionary();
            let ocg_id = writer.insert_object(optional_content_group.into_dictionary().into());

            // Note: The amount of page ops does != the amount of pdf operations.
            // This is because this library is abstracting pdf and each "page op" is usually multiple operations
            let mut operation_writer: OperationWriter =
                OperationWriter::with_capacity(2 + layer.operations.len());

            operation_writer.start_layer(layer_id.clone());
            operations_to_content(&self.resources, layer.operations, &mut operation_writer)?;
            operation_writer.end_section();

            let stream_content = operation_writer.into_stream(Dictionary::default())?;
            let stream_id = writer.insert_object(stream_content.into());

            writer
                .layers
                .insert(layer_id.clone(), WriterLayer { ocg_id, stream_id });
        }

        for page in self.pages {
            let page_id = (!page.fields.is_empty()).then(|| writer.new_object_id());
            let mut layers = Vec::new();
            for layer_id in page.layers {
                let layer = writer
                    .layers
                    .get(&layer_id)
                    .ok_or_else(|| ResourceNotRegistered::LayerId(layer_id.clone()))?;

                layers.push((layer_id, *layer));
            }

            let mut content_ids = Vec::with_capacity(layers.len() + 1);
            // Check if the page has any content. If it does, write the content to the page
            if !page.contents.is_empty() {
                // Note: The amount of page ops does != the amount of pdf operations.
                // This is because this library is abstracting pdf and each "page op" is usually multiple operations
                let mut operation_writer: OperationWriter =
                    OperationWriter::with_capacity(page.contents.len());

                operations_to_content(&self.resources, page.contents, &mut operation_writer)?;
                let content_stream = operation_writer.into_stream(Dictionary::default())?;
                let content_id = writer.insert_object(content_stream.into());
                content_ids.push(content_id);
            }

            let resources_id = if layers.is_empty() {
                writer.uses_shared_resources();
                None
            } else {
                let mut properties = Dictionary::new();
                for (layer_id, layer) in layers {
                    content_ids.push(layer.stream_id);
                    properties.set(layer_id.as_str(), layer.ocg_id);
                }
                let color_space = (!self.resources.spot_colors.is_empty())
                    .then(|| ReferenceOrObject::Reference(writer.color_spaces_id()));
                let ext_g_state = (!self.resources.graphics_states.is_empty())
                    .then(|| ReferenceOrObject::Reference(writer.ext_g_states_id()));
                let resources = Resources {
                    font: Some(ReferenceOrObject::Reference(writer.font_id())),
                    xobject: Some(ReferenceOrObject::Reference(writer.xobjects_id())),
                    properties: Some(properties),
                    color_space,
                    ext_g_state,
                };
                Some(writer.insert_object(resources.into_dictionary().into()))
            };
            let mut annots = Vec::new();
            if let Some(page_id) = page_id {
                let resources_id = writer.form_resources_id(&self.resources);
                let field_writer = FieldWriter::new(&self.resources, resources_id, page_id);
                for field in &page.fields {
                    let written = field_writer.write(field, &mut writer)?;
                    annots.extend(written.widget_ids);
                    writer.form_fields.push(written.field_id);
                }
            }
            let page_dictionary = Page {
                parent_id: writer.pages_id(),
                contents_id: content_ids,
                resources_id,
                media_box: page.media_box.to_array(),
                crop_box: page.crop_box.map(|cb| cb.to_array()),
                art_box: page.art_box.map(|ab| ab.to_array()),
                bleed_box: page.bleed_box.map(|bb| bb.to_array()),
                trim_box: page.trim_box.map(|tb| tb.to_array()),
                rotation: page.rotate.map(Object::from),
                annots,
            }
            .into_dictionary();

            match page_id {
                Some(page_id) => writer.set_page(page_id, page_dictionary),
                None => {
                    writer.new_page(page_dictionary);
                }
            }
        }
        let forms = self
            .resources
            .xobjects
            .render_forms(&self.resources, &mut writer)?;
        // We can consume the rest of the resources as the only parts of the code that needs them now has been converted into pdf operations
        let PdfResources {
            fonts,
            xobjects,
            spot_colors,
            graphics_states,
            ..
        } = mem::take(&mut self.resources);
        let fonts = fonts.dictionary(&mut writer);

        writer.fonts(fonts);

        if !spot_colors.is_empty() {
            writer.color_spaces(spot_colors.dictionary());
        }
        if !graphics_states.is_empty() {
            writer.ext_g_states(graphics_states.dictionary());
        }

        let xobjects = xobjects.dictionary(forms, &mut writer)?;
        writer.xobjects(xobjects);

        writer.finish()
    }
    /// Creates an optional content group (layer) named `name` and returns its ID.
    pub fn create_layer(&mut self, name: &str) -> LayerId {
        self.resources.layers.create_layer(name)
    }
    /// Appends a page to the end of the document.
    pub fn add_page(&mut self, page: PdfPage) {
        self.pages.push(page);
    }

    /// Validates form fields and registers the built-in fonts they use.
    ///
    /// Must run before pages are written, since appearance streams look fonts up while the
    /// resources are still intact.
    fn prepare_form_fields(&mut self) -> TuxPdfResult<()> {
        let mut names = HashSet::new();
        let mut uses_check_marks = false;
        for field in self.pages.iter().flat_map(|page| &page.fields) {
            let name = &field.options().name;
            if !names.insert(name.as_str()) {
                return Err(TuxPdfError::DuplicateFieldName(name.clone()));
            }
            uses_check_marks |= field.uses_check_marks();
            match field.font() {
                Some(FontRef::Builtin(font)) => {
                    self.resources.fonts.register_builtin_font(*font);
                }
                Some(FontRef::External(font_id))
                    if self.resources.fonts.get_external_font(font_id).is_none() =>
                {
                    return Err(ResourceNotRegistered::FontId(font_id.clone()).into());
                }
                _ => {}
            }
        }
        if names.is_empty() {
            return Ok(());
        }
        // The /AcroForm /DA references Helvetica.
        self.resources
            .fonts
            .register_builtin_font(BuiltinFont::Helvetica);
        if uses_check_marks {
            self.resources
                .fonts
                .register_builtin_font(BuiltinFont::ZapfDingbats);
        }
        Ok(())
    }

    /// Pre-rasterizes emoji glyphs used in the document when `RasterizeToImage` mode is active.
    ///
    /// Called automatically during `write_into_pdf_document_writer()`.
    fn prepare_emoji_resources(&mut self) -> TuxPdfResult<()> {
        let pixels_per_em = match self.resources.emoji_render_mode {
            EmojiRenderMode::RasterizeToImage { pixels_per_em } => pixels_per_em,
            EmojiRenderMode::EmbedFont => return Ok(()),
        };

        // Collect all (font_name, glyph_id) pairs that need rasterization
        let mut needed_glyphs: Vec<(String, u16)> = Vec::new();

        for page in &self.pages {
            Self::collect_emoji_glyphs_from_objects(
                &page.contents,
                &self.resources.fonts,
                &mut needed_glyphs,
            );
        }

        // Also check layers
        for layer in self.resources.layers.map.values() {
            Self::collect_emoji_glyphs_from_objects(
                &layer.operations,
                &self.resources.fonts,
                &mut needed_glyphs,
            );
        }

        for xobject in self.resources.xobjects.map.values() {
            if let XObject::Form(form) = xobject {
                Self::collect_emoji_glyphs_from_objects(
                    &form.operations,
                    &self.resources.fonts,
                    &mut needed_glyphs,
                );
            }
        }

        // Deduplicate
        needed_glyphs.sort();
        needed_glyphs.dedup();

        let total = needed_glyphs.len();
        tracing::info!(total, "Preparing emoji glyph rasterization");

        // Group by font_name to avoid repeated lookups
        let mut by_font: BTreeMap<String, Vec<u16>> = BTreeMap::new();
        for (font_name, glyph_id) in needed_glyphs {
            by_font.entry(font_name).or_default().push(glyph_id);
        }

        let mut done = 0usize;
        for (font_name, glyph_ids) in by_font {
            let font = self
                .resources
                .fonts
                .map
                .values()
                .find(|f| f.font_name == font_name);

            let Some(font) = font else {
                continue;
            };

            let rasterized =
                emoji_rasterizer::rasterize_glyphs(&font.font, &glyph_ids, pixels_per_em);

            for (glyph_id, result) in glyph_ids.into_iter().zip(rasterized) {
                done += 1;
                if done.is_multiple_of(100) || done == total {
                    tracing::info!(done, total, "Emoji rasterization progress");
                }
                match result {
                    Ok(image) => {
                        let xobject_id = self.resources.xobjects.add_xobject(image.into());
                        self.resources
                            .emoji_cache
                            .insert(font_name.clone(), glyph_id, xobject_id);
                    }
                    Err(e) => {
                        tracing::warn!(
                            glyph_id,
                            %font_name,
                            "Failed to rasterize emoji glyph: {e}"
                        );
                    }
                }
            }
        }

        Ok(())
    }

    fn collect_emoji_glyphs_from_objects(
        objects: &[PdfObject],
        fonts: &PdfFontMap,
        out: &mut Vec<(String, u16)>,
    ) {
        use crate::graphics::text::TextModifier;

        for object in objects {
            let PdfObject::TextBlock(block) = object else {
                continue;
            };

            // Determine the default font for this block
            let default_font_ref = &block.style.font_ref;

            for line in block.content.iter() {
                for item in &line.items {
                    // Check if this item overrides the font
                    let font_ref = item
                        .modifiers
                        .iter()
                        .find_map(|m| match m {
                            TextModifier::Font(f) => Some(f),
                            _ => None,
                        })
                        .unwrap_or(default_font_ref);

                    let FontRef::External(font_id) = font_ref else {
                        continue;
                    };

                    let Some(parsed_font) = fonts.get_external_font(font_id) else {
                        continue;
                    };

                    if !parsed_font.has_color_glyphs {
                        continue;
                    }

                    // Collect glyph IDs for each character in this text item
                    for c in item.text.chars() {
                        if let Some(glyph_id) = parsed_font.font.glyph_id(c) {
                            out.push((parsed_font.font_name.clone(), glyph_id));
                        }
                    }
                }
            }
        }
    }
}

fn operations_to_content(
    resources: &PdfResources,
    operations: Vec<PdfObject>,
    writer: &mut OperationWriter,
) -> TuxPdfResult<()> {
    for operation in operations {
        operation.write(resources, writer)?;
    }
    Ok(())
}
#[derive(Debug, Clone, Copy)]
pub(crate) struct WriterLayer {
    ocg_id: ObjectId,
    stream_id: ObjectId,
}
#[derive(Default)]
pub(crate) struct DocumentWriter {
    layers: BTreeMap<LayerId, WriterLayer>,
    fonts: Option<ObjectId>,
    xobjects: Option<ObjectId>,
    color_spaces: Option<ObjectId>,
    ext_g_states: Option<ObjectId>,
    pages: Vec<ObjectId>,

    pages_id: Option<ObjectId>,
    /// Top-level form fields, listed in the catalog's `/AcroForm`.
    pub(crate) form_fields: Vec<ObjectId>,
    /// Resource dictionary shared by form `XObjects` and field appearance streams.
    form_resources: Option<ObjectId>,
    uses_shared_resources: bool,
    resources_id: Option<ObjectId>,
    info_dict: Option<ObjectId>,
    catalog_extras: Option<CatalogInfo>,
    document: PdfDocumentWriter,
}
impl DocumentWriter {
    pub fn fonts(&mut self, fonts: Dictionary) {
        let font_id = self.font_id();
        self.document.set_object(font_id, fonts);
    }
    pub fn xobjects(&mut self, xobjects: Dictionary) {
        let xobjects_id = self.xobjects_id();
        self.document.set_object(xobjects_id, xobjects);
    }
    pub fn color_spaces(&mut self, color_spaces: Dictionary) {
        let color_spaces_id = self.color_spaces_id();
        self.document.set_object(color_spaces_id, color_spaces);
    }
    pub fn color_spaces_id(&mut self) -> ObjectId {
        *self
            .color_spaces
            .get_or_insert_with(|| self.document.next_object_id())
    }
    pub fn ext_g_states(&mut self, ext_g_states: Dictionary) {
        let ext_g_states_id = self.ext_g_states_id();
        self.document.set_object(ext_g_states_id, ext_g_states);
    }
    pub fn ext_g_states_id(&mut self) -> ObjectId {
        *self
            .ext_g_states
            .get_or_insert_with(|| self.document.next_object_id())
    }
    pub fn insert_object(&mut self, object: Object) -> ObjectId {
        self.document.add_object(object)
    }
    pub fn new_object_id(&mut self) -> ObjectId {
        self.document.next_object_id()
    }
    pub fn new_page(&mut self, page: Dictionary) -> ObjectId {
        let page_id = self.insert_object(page.into());
        self.pages.push(page_id);
        page_id
    }
    /// Adds a page under an ID reserved earlier with [`new_object_id`](Self::new_object_id).
    pub fn set_page(&mut self, page_id: ObjectId, page: Dictionary) {
        self.document.set_object(page_id, page);
        self.pages.push(page_id);
    }
    pub fn set_object(&mut self, id: ObjectId, object: impl Into<Object>) {
        self.document.set_object(id, object);
    }
    #[cfg(test)]
    pub fn get_object(&self, id: ObjectId) -> Option<&Object> {
        self.document.get_object(&id)
    }
    /// Gets or creates the resource dictionary that form `XObjects` and field appearance
    /// streams share. It points at the document-wide font, `XObject`, color space, and
    /// graphics state dictionaries.
    pub fn form_resources_id(&mut self, resources: &PdfResources) -> ObjectId {
        if let Some(id) = self.form_resources {
            return id;
        }
        let form_resources = Resources {
            font: Some(ReferenceOrObject::Reference(self.font_id())),
            xobject: Some(ReferenceOrObject::Reference(self.xobjects_id())),
            color_space: (!resources.spot_colors.is_empty())
                .then(|| ReferenceOrObject::Reference(self.color_spaces_id())),
            ext_g_state: (!resources.graphics_states.is_empty())
                .then(|| ReferenceOrObject::Reference(self.ext_g_states_id())),
            properties: None,
        };
        let id = self.insert_object(form_resources.into_dictionary().into());
        self.form_resources = Some(id);
        id
    }
    /// Gets or creates a pages object id
    pub fn pages_id(&mut self) -> ObjectId {
        if let Some(pages_id) = self.pages_id {
            pages_id
        } else {
            let pages_id = self.new_object_id();
            self.pages_id = Some(pages_id);
            pages_id
        }
    }
    pub fn font_id(&mut self) -> ObjectId {
        if let Some(font_id) = self.fonts {
            font_id
        } else {
            let font_id = self.new_object_id();
            self.fonts = Some(font_id);
            font_id
        }
    }
    pub fn xobjects_id(&mut self) -> ObjectId {
        if let Some(xobjects_id) = self.xobjects {
            xobjects_id
        } else {
            let xobjects_id = self.new_object_id();
            self.xobjects = Some(xobjects_id);
            xobjects_id
        }
    }
    pub fn uses_shared_resources(&mut self) {
        self.uses_shared_resources = true;
    }
    /// Gets or creates a resources object id
    #[allow(dead_code)]
    pub fn shared_resources_id(&mut self) -> ObjectId {
        if let Some(resources_id) = self.resources_id {
            resources_id
        } else {
            let resources_id = self.new_object_id();
            self.resources_id = Some(resources_id);
            resources_id
        }
    }
    pub(crate) fn finish(self) -> TuxPdfResult<PdfDocumentWriter> {
        let Self {
            fonts,
            xobjects,
            color_spaces,
            ext_g_states,
            pages,
            pages_id,
            form_fields,
            form_resources: _,
            uses_shared_resources,
            resources_id,
            info_dict,
            catalog_extras,
            mut document,
            layers,
        } = self;
        let pages_id = pages_id.ok_or(TuxPdfError::NoPagesCreated)?;
        let shared_resources = if uses_shared_resources {
            let resources = Resources {
                font: fonts.map(ReferenceOrObject::Reference),
                xobject: xobjects.map(ReferenceOrObject::Reference),
                color_space: color_spaces.map(ReferenceOrObject::Reference),
                ext_g_state: ext_g_states.map(ReferenceOrObject::Reference),
                ..Default::default()
            };
            if let Some(resources_id) = resources_id {
                document.set_object(resources_id, resources.into_dictionary());
                Some(resources_id)
            } else {
                Some(document.add_object(resources.into_dictionary()))
            }
        } else {
            None
        };
        document.set_object(
            pages_id,
            PagesObject {
                kids: pages,
                resources: shared_resources,
            }
            .into_dictionary(),
        );

        let mut catalog_object = catalog_extras
            .unwrap_or_default()
            .create_catalog_object(pages_id);
        if !layers.is_empty() {
            let oc_properties = OptionalContentProperties {
                ocgs: layers.into_values().map(|layer| layer.ocg_id).collect(),
                ..Default::default()
            };
            catalog_object.oc_properties = Some(oc_properties);
        }
        if !form_fields.is_empty() {
            let fonts = fonts.ok_or(TuxPdfError::InvalidReference("font dictionary"))?;
            let default_appearance = crate::forms::write::default_appearance(
                &FontRef::Builtin(BuiltinFont::Helvetica),
                0.0,
                &crate::graphics::color::BLACK_RGB,
            );
            catalog_object.acro_form = Some(AcroFormDictionary {
                fields: form_fields,
                fonts,
                default_appearance,
            });
        }
        // Create Catalog object
        let catalog_id = document.add_object(catalog_object.into_dictionary());
        // Point the Root key to the Pages object
        document.trailer.root = Some(catalog_id);
        if let Some(info_dict) = info_dict {
            document.trailer.info = Some(info_dict);
        }
        Ok(document)
    }
}
