extern crate capnpc;

fn main() {
    capnpc::CompilerCommand::new()
        .src_prefix("schemas")
        .file("schemas/sflow.capnp")
        .run()
        .expect("capnp compiles");
}
