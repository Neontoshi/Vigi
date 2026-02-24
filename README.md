# 📝 Rust Todo CLI App

A simple command-line **Todo application** built with **Rust** and **SQLite** using the `rusqlite` crate.
It allows you to create, view, update, and delete tasks directly from the terminal.

---

## 🚀 Features

* ➕ Add new tasks
* 📋 View all tasks
* ✅ Mark tasks as completed
* 🗑️ Delete tasks
* 💾 Persistent storage with SQLite
* 🔁 Simple interactive CLI menu

---

## 🛠️ Tech Stack

* **Rust**
* **rusqlite**
* **SQLite**
* Standard Library (I/O)

---

## 📂 Project Structure

```
.
├── src
│   └── main.rs
├── Cargo.toml
└── todo.db (auto-generated)
```

---

## ⚙️ Installation & Setup

### 1️⃣ Clone the repository

```bash
git clone https://github.com/your-username/rust-todo-cli.git
cd rust-todo-cli
```

### 2️⃣ Install dependencies

Make sure you have Rust installed:

```bash
rustc --version
```

If not, install via:

```bash
https://rustup.rs
```

### 3️⃣ Run the app

```bash
cargo run
```

---

## 🧪 Usage

When you run the program, you’ll see a menu:

```
1. Add a task
2. View tasks
3. Update Task
4. Delete a task
5. Exit
```

### ➕ Add Task

Enter a description and the task will be saved.

### 📋 View Tasks

Displays all tasks with:

* ID
* Status (Pending/Completed)
* Description

### ✅ Update Task

Enter the task ID to mark it as completed.

### 🗑️ Delete Task

Enter the task ID to remove it.

---

## 💾 Database

The app automatically creates a SQLite database file:

```
todo.db
```

Schema:

```sql
CREATE TABLE tasks (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    description TEXT NOT NULL,
    completed INTEGER NOT NULL
);
```

---

## 📌 Future Improvements

* Edit task description
* Toggle completed status
* Task search
* Due dates & timestamps
* Task filtering
* Export to CSV
* REST API version
* GUI version

---

## 🤝 Contributing

Contributions are welcome!

1. Fork the repo
2. Create a feature branch
3. Commit your changes
4. Open a pull request
