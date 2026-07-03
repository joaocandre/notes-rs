// use std::collections::HashMap;
// use std::collections::BTreeSet;
use uuid::Uuid;
use std::io;

use std::fmt::Debug;
use std::fmt::Formatter;
use std::fmt::Error;

use std::fs::File;
use std::io::BufReader;

use xml::reader::{EventReader, XmlEvent as InXmlEvent};
use xml::writer::{EmitterConfig, XmlEvent as OutXmlEvent};


//------------------------------------------------------------------------------
/// @brief      Note type
///
pub struct Note {
    uuid: uuid::Uuid,
    pub title: String,
    pub tags: Vec<String>,
    pub content: String,
}

impl Note {
    //--------------------------------------------------------------------------
    /// @brief      Construct a new note.
    ///
    /// @param      title    Note title.
    /// @param      content  Note content.
    /// @param      tags     Note tags.
    ///
    pub fn new(title: &str, content: &str, tags: &[&str]) -> Note {
        let _tags: Vec<String> = tags.iter().map(|s| String::from(*s)).collect();
        Note {
            uuid: Uuid::new_v4(),
            title: String::from(title.trim()),
            content: String::from(content.trim()),
            tags: _tags,
        }
    }

    //--------------------------------------------------------------------------
    /// @brief      Construct an empty note.
    ///
    pub fn empty() -> Note {
        Note::new("", "", &[])
    }

    //--------------------------------------------------------------------------
    /// @brief      Construct a new note with given *uuid*.
    ///
    /// @param      uuid  Uuid to assign to new note.
    ///
    pub fn from_uuid(uuid: &str) -> Note {
        let uuid : uuid::Uuid = Uuid::parse_str(uuid).expect("UUID string");
        let mut note : Note = Note::empty();
        note.uuid = uuid;

        return note;
    }

    //--------------------------------------------------------------------------
    /// @brief      Interactive (user input) note constructor.
    ///
    pub fn inew() -> Note {
        let mut title = String::new();
        let mut tags = String::new();
        let mut content = String::new();

        // populate with user input
        println!("Title:");
        io::stdin().read_line(&mut title).expect("Failed to read line");
        println!("Tags:");
        io::stdin().read_line(&mut tags).expect("Failed to read line");
        let tags: Vec<&str> = tags.trim().split(',').collect();
        println!("Content:");
        io::stdin().read_line(&mut content).expect("Failed to read line");

        Note::new(&title, &content, &tags)
    }

    //--------------------------------------------------------------------------
    /// @brief      Add tag to note.
    ///
    /// @param      tag        Tag to add.
    ///
    pub fn tag(& mut self, tag: &str) {
        self.tags.push(String::from(tag));
    }

    //--------------------------------------------------------------------------
    /// @brief      Determines whether the note is empty (empty title and content).
    ///
    pub fn is_empty(&self) -> bool {
        if self.title.is_empty() && self.content.is_empty() {
            return true;
        }

        return false;
    }

    //--------------------------------------------------------------------------
    /// @brief      Get HTML from note content (markdown).
    ///
    pub fn parse(&self) -> String {
        // use markdown -> html crate
        // return self.content.to_html();
        return String::from("");
    }

}

impl Debug for Note {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result<(), Error> {
        // writeln!(f, "-------------------------------------------")?;
        writeln!(f, "Note \"{}\":\n", self.title)?;
        // writeln!(f, "\t[{:?}]", self.uuid)?;
        writeln!(f, "{:?} {:?}", self.title, self.tags)?;
        writeln!(f, "{:?}", self.content)?;
        // write!(f, "-------------------------------------------")?;
        Ok(())
    }
}


//------------------------------------------------------------------------------
/// @brief      Note container type
///
pub struct Notebook {
    pub title: String,
    pub notes: Vec<Note>
    // pub notes: HashMap<uuid::Uuid, Note>
    // pub notes: BTreeSet<Note>
}

impl Notebook {
    //--------------------------------------------------------------------------
    /// @brief      Construct a new *empty* notebook.
    ///
    /// @param      title  Notebook title.
    ///
    pub fn new(title: &str) -> Notebook {
        Notebook {
            title: String::from(title.trim()),
            notes: Vec::new()
        }
    }

    //--------------------------------------------------------------------------
    /// @brief      Searches notebook for notes matching given title.
    ///
    /// @param      title      Note title to search for.
    ///
    pub fn get(&self, title: &str) -> Option< &Note > {
        for note in &self.notes {
            if note.title == title {
                return Some(note);
            }
        }

        return None;
    }

    //--------------------------------------------------------------------------
    /// @brief      Gets notes with given *tag*
    ///
    /// @param      tag        The tag to filter notes with.
    ///
    /// @todo       Allow passing multiple tags.
    ///
    pub fn with_tag(&self, tag: &str) -> Vec< &Note > {
        let mut notes : Vec< &Note > = Vec::new();
        for note in &self.notes {
            if note.tags.contains(&String::from(tag)) {
                notes.push(note);
            }
        }

        return notes;
    }

    //--------------------------------------------------------------------------
    /// @brief      Deletes note with given *title*
    ///
    /// @param      title      The title of the note to delete.
    ///
    /// @return     (moved) Note instance.
    ///
    pub fn delete(&mut self, title: &str) -> Option< Note > {
        for (index, note) in self.notes.iter().enumerate() {
            if note.title == title {
                return Some(self.notes.remove(index));
            }
        }

        return None;
    }

    //--------------------------------------------------------------------------
    /// @brief      Gets *unique* note tags.
    ///
    /// @note       Shared/repeated tags are filtered.
    ///
    pub fn get_tags(&self) -> Vec< &String > {
        let mut tags : Vec< &String > = Vec::new();
        for note in &self.notes {
            for tag in &note.tags {
                if !tags.contains(&tag) {
                    tags.push(tag);
                }
            }
        }

        return tags;
    }

    //--------------------------------------------------------------------------
    /// @brief      Gets *all* note titles.
    ///
    pub fn get_titles(&self) -> Vec< &String > {
        let mut titles : Vec< &String > = Vec::new();
        for note in &self.notes {
            if !titles.contains(&&note.title) {
                titles.push(&note.title);
            }
        }

        return titles;
    }

    //--------------------------------------------------------------------------
    /// @brief      Prints given *notes*.
    ///
    pub fn show(notes: Vec< &Note >) {
        for note in notes {
            println!("{:?}", note);
        }
    }

    //--------------------------------------------------------------------------
    /// @brief      Loads a notebook from a XML file.
    ///
    /// @param      file  Local file w/ notebook contents.
    ///
    /// @todo       Test how it behaves w/ multiple notebooks on the same file.
    ///
    pub fn load(file: &str) -> std::io::Result<Notebook> {
        let buffer = File::open(file)?;
        let buffer = BufReader::new(buffer);
        let parser = EventReader::new(buffer);

        let mut notebook = Notebook::new("");
        let mut in_note : bool = false;
        for e in parser {
            match e {
                Ok(InXmlEvent::StartElement { name, attributes, .. }) => {
                    if name.local_name == "notebook" {
                        for attribute in &attributes {
                            if attribute.name.local_name == "title" {
                                notebook.title = attribute.value.clone();
                                break;
                            }
                        }
                    }
                    if name.local_name == "note" {
                        in_note = true;
                        let mut title = String::new();
                        let mut uuid = String::new();
                        let mut tags: Vec<String> = Vec::new();
                        for attribute in &attributes {
                            if attribute.name.local_name == "title" {
                                title = attribute.value.clone();
                            }
                            if attribute.name.local_name == "uuid" {
                                uuid = attribute.value.clone();
                            }
                            if attribute.name.local_name == "tags" {
                                tags = attribute.value.split(',').into_iter().map(|s| String::from(s)).collect();
                            }
                        }
                        let mut note : Note = Note::from_uuid(&uuid);
                        note.title = title;
                        note.tags = tags;
                        notebook.notes.push(note);
                    }
                }
                Ok(InXmlEvent::Characters(content)) => {
                    if in_note == true && let Some(current) = notebook.notes.last_mut() {
                        current.content = content.clone();
                    }
                }
                Ok(InXmlEvent::EndElement { name }) => {
                    if name.local_name == "note" {
                        in_note = false;
                    }
                    if name.local_name == "notebook" {
                        break;
                    }
                }
                Err(e) => {
                    println!("Error loading notebook: {e}");
                    break;
                }
                _ => {}
            }
        }

        Ok(notebook)
    }

    //--------------------------------------------------------------------------
    /// @brief      Exports notebook to file (XML).
    ///
    /// @param      file       Path to local file.
    ///
    pub fn save(&self, file: &str) -> std::io::Result<()> {
        let output = File::create(file)?;
        let mut writer = EmitterConfig::new()
            .perform_indent(true)
            .create_writer(output);

        if let Err(e) = writer.write(OutXmlEvent::start_element("notebook").attr("title", &self.title)) {
            panic!("Write error: {e}")
        }

        // serialize each note
        for note in &self.notes {
            if let Err(e) = writer.write(OutXmlEvent::start_element("note").attr("title", &note.title)
                                                                           .attr("uuid", &String::from(note.uuid))
                                                                           .attr("tags", &(note.tags).join(","))) {
                panic!("Write error: {e}")
            }
            if let Err(e) = writer.write(OutXmlEvent::characters(&note.content)) {
                panic!("Write error: {e}")
            }
            if let Err(e) = writer.write(OutXmlEvent::end_element()) {
                panic!("Write error: {e}")
            }
        }

        if let Err(e) = writer.write(OutXmlEvent::end_element()) {
            panic!("Write error: {e}")
        }

        Ok(())
    }
}

impl Debug for Notebook {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result<(), Error> {
        writeln!(f, "-------------------------------------------")?;
        writeln!(f, "Notebook \"{}\":\n", self.title)?;
        for (index, note) in self.notes.iter().enumerate() {
            writeln!(f, "[{:?}] ---------------------------------------", index)?;
            writeln!(f, "{:?}", note)?;
        }
        writeln!(f, "-------------------------------------------")?;
        Ok(())
    }
}

