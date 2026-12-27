mod user;

fn main() {
    stack_value();
    variable_ownership_move();
    user::struct_ownership_single_thread();
    user::struct_ownership_multi_thread();

    variable_ownership_fn();
}

fn stack_value()
{
    println!("\n\nstack_value function:\n");

    let stack_value: u8 = 10;
    println!("u8 value: {}\nstack: {:p}\nheap: {:p}\n", stack_value, &stack_value, &stack_value);

    let stack_value2: u8 = stack_value;
    println!("u8 value: {}\nstack: {:p}\nheap: {:p}\n", stack_value2, &stack_value2, &stack_value2);

    let string_value: String = String::from("Hello, world!");
    println!("String value: {}\nstack: {:p}\nheap: {:p}\n", string_value, &string_value, &*string_value);
}

fn variable_ownership_fn()
{
    println!("\n\nvariable_ownership_fn function:\n");

    let a = String::from("Hello, A!");
    let b = String::from("Hello, B!");
    let mut c = String::from("Hello, C!");

    example_fn(
        a,      // Moving `a` into the function
        &b,     // Borrowing `b` immutably
        &mut c  // Borrowing `c` mutably
    );

    // println!("a: {}\nstack: {:p}\nheap: {:p}\n", a, &a, &*a);
    //
    // Accessing `a` in println! would result in a compile-time error because `a`
    // has been moved into the function and is no longer valid in this scope.
    //

    println!("b: {}\nstack: {:p}\nheap: {:p}\n", b, &b, &*b);
}

fn example_fn(
    a: String,
    b: &String,
    c: &mut String,
) {
    println!("a: {}\nstack: {:p}\nheap: {:p}\n", a, &a, &*a);
    println!("b: {}\nstack: {:p}\nheap: {:p}\n", b, &b, &**b);
    println!("c: {}\nstack: {:p}\nheap: {:p}\n", c, &c, &**c);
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
