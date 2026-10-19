# Component

A component is a crate of the engine, or a module inside one when the module carries a
design of its own: `pack`, `sim-core`, `conformance`, and later the macro tier or the Bevy
shell. A component node says what the code does, what it depends on, which scenario kinds it
implements and which contract terms it enforces. Its `source_path` points at the code, so a
reader can always check the node against the tree.

See the [component class definition](../component.ont.yml).
