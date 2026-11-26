/*!
 * # Layouts
 *
 * This module contains the layout system for this PDF library.
 * Layouts will allow you to build pdf files with ease and without as much fear of the layout breaking.
 * or a ton of boilerplate code.
 *
 * ## Available Layouts
 * - [Table Layout](table::Table)
 * - [Taffy Layout](taffy_layout::PdfTaffyLayout) (Requires the `taffy` feature) will allow you to create flex boxes and grid layouts
 *
 */
use thiserror::Error;

mod layout_type;
pub use layout_type::*;

/// Tables with headers, column rules, and automatic page breaks.
pub mod table;
/// Flex and grid layouts powered by [taffy](https://github.com/DioxusLabs/taffy).
#[cfg(feature = "taffy")]
pub mod taffy_layout;
/// Re-export of the taffy crate.
///
/// When using [`taffy_layout`], import this prelude with
/// `use tux_pdf::layouts::taffy_crate::prelude::*;`.
///
/// Some taffy types are renamed (for example `TaffySize`, `TaffyStyle`) so they do not
/// conflict with tux-pdf's own types.
#[cfg(feature = "export-taffy")]
pub mod taffy_crate {
    #[doc(hidden)]
    pub use taffy;

    /// taffy's prelude, with conflicting names prefixed by `Taffy`.
    pub mod prelude {
        pub use taffy::{
            geometry::{Line as TaffyLine, Rect as TaffyRect, Size as TaffySize},
            style::{
                AlignContent, AlignItems, AlignSelf, AvailableSpace, BoxSizing, Dimension, Display,
                JustifyContent, JustifyItems, JustifySelf, LengthPercentage, LengthPercentageAuto,
                Position as TaffyPosition, Style as TaffyStyle,
            },
            style_helpers::{
                FromLength, FromPercent, TaffyAuto, TaffyFitContent, TaffyMaxContent,
                TaffyMinContent, TaffyZero, auto, fit_content, length, max_content, min_content,
                percent, zero,
            },
            tree::{
                Layout as TaffyLayout, LayoutPartialTree, NodeId, PrintTree, RoundTree,
                TraversePartialTree, TraverseTree,
            },
        };

        pub use taffy::style::{FlexDirection, FlexWrap};

        pub use taffy::style::{
            GridAutoFlow, GridPlacement, GridTemplateComponent, GridTemplateRepetition,
            MaxTrackSizingFunction, MinTrackSizingFunction, RepetitionCount, TrackSizingFunction,
        };
        pub use taffy::style_helpers::{
            TaffyGridLine, TaffyGridSpan, evenly_sized_tracks, flex, fr, line, minmax, repeat, span,
        };

        pub use taffy::TaffyTree;
    }
}
/// Layout related errors
#[derive(Debug, PartialEq, Error)]
pub enum LayoutError {
    /// An item could not be resized
    #[error("Unable to resize the item")]
    UnableToResize,
    /// An error occurred within taffy
    #[cfg(feature = "taffy")]
    #[error(transparent)]
    TaffyError(#[from] taffy::TaffyError),
    /// An error occurred within the table layout
    #[error(transparent)]
    TableError(#[from] table::TableError),
}
