use bitflags::bitflags;

bitflags! {
    /// Field flags (`/Ff`).
    ///
    /// PDF 32000-1:2008 Tables 221, 226, 228 and 230. Bit positions in the spec are 1-based.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
    pub struct FieldFlags: i64 {
        /// Bit 1
        const READ_ONLY = 1;
        /// Bit 2
        const REQUIRED = 1 << 1;
        /// Bit 3
        const NO_EXPORT = 1 << 2;
        /// Bit 13 (text)
        const MULTILINE = 1 << 12;
        /// Bit 14 (text)
        const PASSWORD = 1 << 13;
        /// Bit 15 (button)
        const NO_TOGGLE_TO_OFF = 1 << 14;
        /// Bit 16 (button)
        const RADIO = 1 << 15;
        /// Bit 17 (button)
        const PUSH_BUTTON = 1 << 16;
        /// Bit 18 (choice)
        const COMBO = 1 << 17;
        /// Bit 19 (choice)
        const EDIT = 1 << 18;
        /// Bit 20 (choice)
        const SORT = 1 << 19;
        /// Bit 21 (text)
        const FILE_SELECT = 1 << 20;
        /// Bit 22 (choice)
        const MULTI_SELECT = 1 << 21;
        /// Bit 23 (text, choice)
        const DO_NOT_SPELL_CHECK = 1 << 22;
        /// Bit 24 (text)
        const DO_NOT_SCROLL = 1 << 23;
        /// Bit 25 (text)
        const COMB = 1 << 24;
        /// Bit 26 (button)
        const RADIOS_IN_UNISON = 1 << 25;
        /// Bit 26 (text)
        const RICH_TEXT = 1 << 25;
        /// Bit 27 (choice)
        const COMMIT_ON_SEL_CHANGE = 1 << 26;
    }
}

bitflags! {
    /// Annotation flags (`/F`).
    ///
    /// PDF 32000-1:2008 Table 165. Bit positions in the spec are 1-based.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
    pub struct AnnotationFlags: i64 {
        /// Bit 1
        const INVISIBLE = 1;
        /// Bit 2
        const HIDDEN = 1 << 1;
        /// Bit 3
        const PRINT = 1 << 2;
        /// Bit 4
        const NO_ZOOM = 1 << 3;
        /// Bit 5
        const NO_ROTATE = 1 << 4;
        /// Bit 6
        const NO_VIEW = 1 << 5;
        /// Bit 7
        const READ_ONLY = 1 << 6;
        /// Bit 8
        const LOCKED = 1 << 7;
        /// Bit 9
        const TOGGLE_NO_VIEW = 1 << 8;
        /// Bit 10
        const LOCKED_CONTENTS = 1 << 9;
    }
}
