# SM3 for Makoto

This Apache-2.0 Kamotsu library implements the 256-bit SM3 digest used in SM2 signature verification. It supports incremental hashing and accepts bounded slices of larger messages. Invalid update bounds and unrepresentable bit lengths leave the running state intact.

Run `kamotsu --package . test --native` for the public known-answer and error cases. Run `python3 conformance/compare.py --kamotsu /path/to/kamotsu` to compare 258 message lengths and chunk boundaries with RustCrypto sm3 0.5.0 in both the Makoto interpreter and the checked native executable.
