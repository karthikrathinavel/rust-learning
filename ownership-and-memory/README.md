Ownership and borrowing

Every value in Rust has an owner. There can only be one owner at a time. When the owner goes out of scope, the value is dropped (its resources are released) - Preventing `double free Problem` - a category of memory management error.

`Double Free Problem`: Imagine both variables independently believe they own the same memory. If both tried to release the memory when they went out of scope, the same memory could be released twice.

Rust approach: Prevent multiple parts of a program from incorrectly modifying or accessing the same memory. `Memory Safety`, `High performance` and `No need for garbage collector`
