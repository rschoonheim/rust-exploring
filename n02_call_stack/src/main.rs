use std::backtrace::Backtrace;
use std::mem::size_of;

#[derive(Debug)]
struct A {
    x: u8,
    y: u32,
    z: u16,
}

fn main() {

    // When calling the `add` function, there is an new
    // stack frame created for the function call. The `a` and
    // `b` arguments are stored in the stack frame with their
    // respective values. The frame will look something like this:
    //
    // | property           | value             | description                                      |
    // |--------------------|-------------------|--------------------------------------------------|
    // | return_address     | 0x7ffee3bff5c8    | The address to return to after the function call |
    // | symbol             | a                 | The name of the variable                         |
    // | value              | 5                 | The value of the variable                        |
    // | symbol             | b                 | The name of the variable                         |
    // | value              | 10                | The value of the variable                        |
    //
    // When the function starts executing, it has access to the values of `a` and `b` in its frame.
    // When the function returns, the program counter jumps back to the return address, and the
    // stack frame is popped off the stack, effectively removing `a` and `b` from memory.
    //
    // The communication of results between the called function and the calling function is done
    // through CPU registers and not through the stack / stack frame. The stack only holds info
    // about the function call, its arguments, and the return address.
    //
    let result = add(5, 10);
    println!("The result of adding 5 and 10 is: {} at {:p}", result, &result);

    // Return values can be communicated in two ways:
    //  1. By value,
    //  2. By reference.
    //
    // Which method is used depends on the size of the return value. If the value fits in CPU
    // registers (max 16-bytes), it will be returned by value.
    //
    // If the value is larger than 16 bytes, the value is copied to heap memory and a pointer
    // to the heap memory is returned to the caller using CPU registers. Copying the value to
    // heap memory comes with a performance cost making <= 16-byte values preferable over larger
    // values.
    //
    println!("Size of struct A: {} bytes", size_of::<A>());

    let a = A { x: 255, y: 255, z: 255 };
    println!("Size of struct A instance with values: {} bytes", size_of_val(&a));
    println!("A: {}, {}, {}", a.x, a.y, a.z);

    let a_address_heap = &a as *const A;
    println!("a: {:?}\nstack: {:p}\nheap: (not a Pointer, direct value location) {:p}\n", a, &a, a_address_heap);


    // Variable `b` is bigger than 16 bytes causing it to be stored in heap memory.
    // The stack memory will only hold a pointer to the base address of the heap memory
    // where the value is stored.
    //
    // The stack entry for variable `b` will look something like this:
    //
    // | property | value                    | description                                                                       |
    // |----------|--------------------------|-----------------------------------------------------------------------------------|
    // | symbol   | b                        | The name of the variable                                                          |
    // | value    | pointer to heap memory   | The value of the variable, a pointer to the heap memory where the value is stored |
    //

    println!("\nB Variable:\n");

    let b = String::from("Hello, B!");
    println!("Size of String instance with values: {} bytes", size_of_val(&b));

    let b_address_heap = &*b as *const str;
    println!("b: {}\nstack: {:p}\nheap: {:p}\n", b, &b, b_address_heap);

    // Variable `c` is a reference to a String instance returned by a function.
    //
    println!("\nC Variable:\n");
    let c = return_value_by_reference();
    println!("Size of &str instance with values: {} bytes", size_of_val(&c));
    let c_address_heap = &*c as *const str;
    println!("c: {}\nstack: {:p}\nheap: {:p}\n", c, &c, c_address_heap);

    // Variable `d` is a direct value returned by a function.
    //
    let d = direct_value_return();
    println!("Size of i32 instance with values: {} bytes", size_of_val(&d));
    println!("d: {}\nstack: {:p}\nheap: (not a Pointer, direct value location) {:p}\n", d, &d, &d);
}

fn direct_value_return() -> i32 {
    42
}

fn return_value_by_reference() -> &'static str {
    "Hello, World!"
}


#[inline(never)]
fn add(a: i32, b: i32) -> i32 {
    let backtrace = Backtrace::force_capture();
    println!("{backtrace}");

    let result = a + b;

    println!("a      :  {:p} = {}", &a, a);
    println!("b      :  {:p} = {}", &b, b);
    println!("result :  {:p} = {}", &result, result);

    result
}

