// TODO: replace this with &str if possible
#[derive(Debug)]
pub enum MessageSource {
    RegularChannel,
    LocalChannel,
    User,
}

pub struct Message {
    src: MessageSource,
    content: String,
}