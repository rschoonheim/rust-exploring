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


pub fn struct_ownership() {

    println!("\n\nStruct Ownership\n");

    let mut user_a = User::new(String::from("Bob"), 30);

    // When updating the age of user_a, the ownership of the struct is borrowed
    // mutably by the update_age method. This means that user_a can no longer be
    // used to access the struct until the update_age method has finished executing.
    //
    user_a.update_age(31);

    // When execution reaches this point, the ownership of the struct is returned back
    // to user_a, and it can be used again.
    //
    println!("after update user_a: {}\nstack: {:p}\nheap: {:p}\n", user_a, &user_a, &*user_a.name);

}
