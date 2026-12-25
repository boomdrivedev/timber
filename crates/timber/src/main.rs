//! The `timber` program: the name of its build, which this package's build
//! script gives, handed to the library that holds the command line. A
//! commit compiles this package again, so it holds nothing else
//! (a-build-names-its-revision-and-takes-nothing-from-outside-its-tree).

fn main() {
    timber_command::main(timber_command::Build {
        tree: env!("TIMBER_TREE"),
        built_by: env!("TIMBER_BUILD"),
    })
}
