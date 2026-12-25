use std::fmt::Display;

struct User {
    name: String,
    age: u8,
}

impl User {
    pub fn new(name: String, age: u8) -> User {
        User { name, age }
    }

    fn update_age(&mut self, new_age: u8) {
        println!("Update_age stack: {:p}\nHeap: {:p}\n", &self, &*self.name);
        self.age = new_age;
    }
}

impl Display for User {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "User {{ name: {}, age: {} }}", self.name, self.age)
    }
}


pub fn struct_ownership_single_thread() {

    println!("\n\nStruct Ownership single thread:\n");
    let mut user_a = User::new(String::from("Bob"), 30);

    // When calling `update_age` method, the ownership of the struct is borrowed
    // mutably by the function. This means that `user_a` can no longer be used to
    // access the struct until the `update_age` method has finished executing.
    //
    // `&self` is a reference to the struct, meaning that there is no additional
    // stack entry created for accessing the struct. `&self` is a pointer to the
    // stack entry of the struct.
    //
    user_a.update_age(31);

    // When execution reaches this point, the ownership of the struct is returned back
    // to user_a, and it can be used again.
    //
    println!("after update user_a: {}\nstack: {:p}\nheap: {:p}\n", user_a, &user_a, &*user_a.name);
}

pub fn struct_ownership_multi_thread() {
    println!("\n\nStruct Ownership multi thread:\n");

    let mut user_a = User::new(String::from("Bob"), 30);

    println!(
        "Main thread: {}\nstack: {:p}\nheap: {:p}\n",
        user_a, &user_a, user_a.name.as_ptr()
    );

    // Scope is used to ensure that ownership of the `user_a` struct is not moved
    // to the worker thread. Instead, the worker thread borrows the struct mutably.
    //
    // When no scope is used, the ownership of the `user_a` struct is moved to
    // the worker thread, resulting in a `drop` of the struct when the lifetime
    // of the thread ends.
    //
    std::thread::scope(|scope| {
        // Spawning a worker thread that borrows
        // the `user_a` struct mutably.
        //
        scope.spawn(|| {
            user_a.update_age(31);

            println!(
                "Worker thread: {}\nstack: {:p}\nheap: {:p}\n",
                user_a, &user_a, user_a.name.as_ptr()
            );
        });
    });

    // When the scope ends, the ownership of the `user_a` struct is
    // returned back to the main thread, and we can access it again.
    //
    println!(
        "Main thread after update: {}\nstack: {:p}\nheap: {:p}\n",
        user_a, &user_a, user_a.name.as_ptr()
    );
}