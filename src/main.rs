use rusqlite::{Connection, params};
use std::{io::{self, Write}, str::FromStr};

struct Task {
    id: u32,
    description: String,
    completed: bool
}

impl Task {
    fn display(&self){
        let status = if self.completed { "Completed" } else { "Pending" };
        println!("{:<5} {:<10} {:<50}", self.id, status, self.description);
    }
} 

struct TodoApp {
    conn: Connection,
}

impl TodoApp {
    fn new() -> Self {
        let conn = Connection::open("todo.db").expect("Failed to open database");

        conn.execute(
            "CREATE TABLE IF NOT EXISTS tasks (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                description TEXT NOT NULL,
                completed INTEGER NOT NULL
            )",
            [],
        ).expect("Failed to create table");

        Self { conn }
    }

    fn add_task(&self){
        let description: String = get_input("\nEnter task description: ");

        self.conn.execute(
            "INSERT INTO tasks (description, completed) VALUES (?1, 0)",
            params![description],
        ).expect("Failed to insert task");

        println!("\nTask added successfully!");
    }

    fn view_task(&self){
        let mut stmt = self.conn
            .prepare("SELECT id, description, completed FROM tasks")
            .unwrap();

        let task_iter = stmt.query_map([], |row| {
            Ok(Task {
                id: row.get(0)?,
                description: row.get(1)?,
                completed: row.get::<_, i32>(2)? == 1,
            })
        }).unwrap();

        println!("\n{:<5} {:<10} {:<50}", "ID", "Status", "Description");

        let mut empty = true;
        for task in task_iter {
            empty = false;
            task.unwrap().display();
        }

        if empty {
            println!("No tasks available.");
        }
    }

    fn update_task(&self){
        let id: u32 = get_input("\nEnter task ID to mark as completed: ");

        let affected = self.conn.execute(
            "UPDATE tasks SET completed = 1 WHERE id = ?1",
            params![id],
        ).unwrap();

        if affected > 0 {
            println!("\nTask marked as completed!");
        } else {
            println!("\nTask not found.");
        }
    } 

    fn delete_task(&self){
        let id: u32 = get_input("\nEnter task ID to delete: ");

        let affected = self.conn.execute(
            "DELETE FROM tasks WHERE id = ?1",
            params![id],
        ).unwrap();

        if affected > 0 {
            println!("\nTask {} deleted successfully!", id);
        } else {
            println!("\nTask not found.");
        }
    }
}

fn main(){

    let app = TodoApp::new();

    loop{
        println!("\n============TODO-APP============\n");
        println!("1. Add a task");
        println!("2. View tasks");
        println!("3. Update Task");
        println!("4. Delete a task");
        println!("5. Exit\n");

        let choice: u32 = get_input("\nEnter your choice: ");

        match choice {
            1 => app.add_task(),
            2 => app.view_task(),
            3 => app.update_task(),
            4 => app.delete_task(),
            5 => {
                println!("\nGoodbye!\n");
                break
            },
            _ => println!("\nInvalid choice. Please try again."),
        }
    }
}

fn get_input<T: FromStr>(prompt: &str) -> T {
    loop{
        print!("{}", prompt);
        io::stdout().flush().unwrap();

        let mut input = String::new();
        std::io::stdin().read_line(&mut input).expect("Failed to read line");

        match input.trim().parse::<T>() {
            Ok(value) => return value,
            Err(_) => println!("Invalid input, please try again."),
        }
    }
}