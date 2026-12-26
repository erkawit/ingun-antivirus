# Public keys

The apps accept a new version only with a signature by a key in `release.txt`, and new threat definitions only with one by a key in
`definitions.txt`. These are the public halves. They can check a signature but not make one, so everyone may see them.

One key per line, ECDSA P-256 as SubjectPublicKeyInfo in Base64. Text after `#` is ignored. An empty list means that nothing is
accepted. To replace a key, release a version with the old and the new key, and take the old one out in the version after it.

[SECURITY.md](../SECURITY.md) says who holds the private halves.
