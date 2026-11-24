pub mod err;
pub use err::{ ParseErr, ReadErr };

use std::error::Error;

#[derive(Debug, Eq, PartialEq)]
pub struct Task {
    pub id: u32,
    pub description: String,
    pub level: u32,
}

#[derive(Debug, Eq, PartialEq)]
pub struct TodoList {
    pub title: String,
    pub tasks: Vec<Task>,
}

impl TodoList {
    pub fn get_todo(path: &str) -> Result<TodoList, Box<dyn Error>> {
        let content = match std::fs::read_to_string(path) {
            Ok(vl) => vl,
            Err(error) => {
                return Err(
                    Box::new(ReadErr {
                        child_err: Box::new(error),
                    })
                );
            }
        };

        let parsed = match json::parse(&content) {
            Ok(vl) => { vl }
            Err(error) => {
                return Err(Box::new(ParseErr::Malformed(Box::new(error))));
            }
        };
        let ts = &parsed["tasks"];
        let mut tasks: Vec<Task> = Vec::new();
        if ts.len() == 0 {
            return Err(Box::new(ParseErr::Empty));
        }
        for i in ts.members() {
            let id = i["id"]
                .as_u32()
                .ok_or_else(|| {
                    Box::new(
                        ParseErr::Malformed(Box::new(std::io::Error::other("invalid ")))
                    ) as Box<dyn Error>
                })?
                ;
            let desc = i["description"]
                .as_str()
                .ok_or_else(|| {
                    Box::new(
                        ParseErr::Malformed(Box::new(std::io::Error::other("Invalid description")))
                    ) as Box<dyn Error>
                })?
                .to_string();
            let level = i["level"]
                .as_u32()
                .ok_or_else(|| {
                    Box::new(
                        ParseErr::Malformed(Box::new(std::io::Error::other("invalid level")))
                    ) as Box<dyn Error>
                })?;
            let task = Task {
                id,
                description: desc,
                level,
            };
            tasks.push(task);
        }
        Ok(TodoList {
            title: parsed["title"].as_str().ok_or_else(|| {
                    Box::new(
                        ParseErr::Malformed(Box::new(std::io::Error::other("invalid ")))
                    ) as Box<dyn Error>
                })?.to_string(),
            tasks: tasks,
        })
    }
}
