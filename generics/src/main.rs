#[derive(Debug)]
enum DigitalContent {
    AudioFile,
    VideoFile
}

#[derive(Debug)]
struct ChatMessage<T> {
    content: T,
    time: String
}

impl ChatMessage<DigitalContent> {
    fn consume_entertainment (&self) {
        println!("Watching the {:?}",self.content)
    }
}

impl<T> ChatMessage<T> {
    fn retrieve_time(&self) -> String {
        self.time.clone()
    }
}
fn main() {
    let chatmessage = ChatMessage {
        content: "Hello, World!",
        time: "12:00".to_string(),
    };

    let chatmessage2 = ChatMessage{
        content: String::from("Hello world"),
        time: "12:00".to_string(),
    };

    let chatmessage3 = ChatMessage{
        content: DigitalContent::AudioFile,
        time: "12".to_string()
    };
    chatmessage3.consume_entertainment();
    chatmessage2.retrieve_time();

}
