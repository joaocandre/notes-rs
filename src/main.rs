use std::io;
use std::env;

pub mod note;
use note::Note;
use note::Notebook;

// 1. show
// 2. new <title>
// 3. delete <title>
// 4. sync [file]  -> if a source exists, no file name is needed, else need name for export operation
// 5. load <file>

fn main() -> std::io::Result<()> {
    let args: Vec<String> = env::args().collect();
    let mut file = String::new();

    for arg in &args[1..] {
        if arg.chars().next().unwrap() == '-' {
            continue;
        }

        file = arg.clone();
        break;
    }

    // initialize notebook
    let mut notebook: Notebook = Notebook::new("notes");
    if !file.is_empty() {
        notebook = Notebook::load(&file)?;
    }
    // notebook.show();

    println!("{:?}", notebook.get_tags());
    println!("{:?}", notebook.get_titles());

    // if no option enter interactive mode
    loop {
        let mut cmd = String::new();
        io::stdin().read_line(&mut cmd)
                   .expect("Failed to read line");

        let args: Vec<&str> = cmd.trim().split(' ').collect();
        assert!(args.len() > 0, "Invalid command!");

        match args[0] {
            "new" => {
                let note = Note::inew();
                notebook.notes.push(note);
            },
            "show" => {
                if args.len() > 1 {
                    if let Some(note) = notebook.get(args[1]) {
                        // note.show();
                        println!("{:?}", note);
                    } else {
                        println!("No note titled {:?} found", args[1]);
                    }
                } else {
                    println!("{:?}", notebook);
                    // notebook.show();
                }
            },
            "tag" => {
                if args.len() > 1 {
                    let notes = notebook.with_tag(args[1]);
                    for note in &notes {
                        // note.show();
                        println!("{:?}", note);
                    }
                } else {
                    println!("Usage: tag <value>");
                }
            },
            "load" => {
                if args.len() > 1 {
                    Notebook::load("test.xml")?;
                } else {
                    println!("Usage: tag <value>");
                }

            },
            "delete" => {
                if args.len() > 1 {
                    if let Some(_note) = notebook.get(args[1]) {
                        notebook.delete(args[1]);
                    } else {
                        println!("No note titled {:?} found", args[1]);
                    }
                }
            },
            "sync" => {
                let mut file = String::new();
                if args.len() > 1 {
                    file = String::from(args[1]);
                }
                if let Err(_result) = notebook.save(&file) {
                    println!("Error!!!!");
                }
            },
            &_ => { println!("Unknown command"); }  // todo!(),
        }

        println!("");
   }

}
