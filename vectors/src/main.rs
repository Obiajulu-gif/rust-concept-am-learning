#[derive(Debug)]
struct File {
    name: String,
}

#[derive(Debug)]
struct Folder {
    name: String,
    contents: Vec<File>,
}

impl Folder {
    fn new(name: String) -> Self {
        Folder {
            name,
            contents: Vec::new(),
        }
    }

    fn create_file(&mut self, name: String) {
        let file = File { name };
        self.contents.push(file);
    }

    fn delete_file(&mut self, index: usize) -> File {
        self.contents.remove(index)
    }

    fn get_file(&self, index: usize) -> Option<&File> {
        self.contents.get(index)
    }
}
fn main() {
    let mut new_folder = Folder::new(String::from("Emmanuel Folder"));

    new_folder.create_file(String::from("Obiajulu file"));
    new_folder.create_file(String::from("Okoye file"));
    new_folder.create_file(String::from("Emmanuel file"));

    println!("{new_folder:?}");
    
    new_folder.delete_file(1);
    println!("{new_folder:?}");
    
    let get_file_v = new_folder.get_file(1);
    match get_file_v {
        Some(value) => {
            println!("{value:?}");
        },
        None => {
            println!("There was no file")
        }
    }

}
