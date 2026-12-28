use crate::context::InputSectionId;

pub(crate) struct Segment {
    pub(crate) start: u64,
    pub(crate) size: Option<usize>,   /* resolved size */
    pub(crate) offset: Option<usize>, /* file offset */
    pub(crate) input_sections: Vec<InputSectionId>,
}
