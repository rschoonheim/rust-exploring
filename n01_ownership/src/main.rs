mod user;

fn main() {
    variable_ownership_move();
    user::struct_ownership_single_thread();
    user::struct_ownership_multi_thread();
}

/**
 * When assigning a value to a variable there will be an entry in the stack memory
 * for that variable.
 *
 * The entry in the stack memory will look something like this:
 * | property | value | description |
 * |----------|-------|-------------|
 * | symbol   | a     | The name of the variable |
 * | value    | pointer or direct value | The value of the variable, can be a direct value or a pointer to some value in the heap memory |
 *
 * The type of the value will determine whether the value is stored directly in the stack or it will
 * be stored in the heap memory and the stack will only hold a pointer to that value. This influences
 * how the ownership of the value is handled when assigning it to another variable.
 *
 * ## Direct Value
 * When working with a direct value, the value is copied to the new variable and both variables will
 * have their own copy of the value. This means that both variables can be used independently and
 * modifying one variable will not affect the other.
 *
 * ## Pointer Value
 * When working with a pointer value, the value is not copied to the new variable. Instead
 * the ownership of the value is moved to the new variable. This means that the original variable
 * can no longer be used to access the value because the stack-entry no longer contains a pointer
 * to the value.
 *
 *
 */
fn variable_ownership_move() {
    // Direct value:
    //
    let direct_a: u8 = 10;
    println!("direct_a: {}\nstack: {:p}\n", direct_a, &direct_a);

    let direct_b: u8 = direct_a; // Copy value of `direct_a`
    println!("direct_b: {}\nstack: {:p}\n", direct_b, &direct_b);

    // Pointer value:
    //
    let a: String = String::from("Hello, world!");
    println!("a: {}\nstack: {:p}\nheap: {:p}\n", a, &a, &*a);

    let b: String = a;
    println!("b: {}\nstack: {:p}\nheap: {:p}\n", b, &b, &*b);
}
