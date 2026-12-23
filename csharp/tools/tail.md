
## Release notes

### Unreleased

- The C# binding calls the C library with source-generated `LibraryImport`.
- It has a method for each function of the C library, one exception class and the loader described above.

See the [full release notes](https://github.com/ricemath/ricemath-algebras/blob/main/CHANGELOG.md).
The binding version follows the version of the C library.

## Help

Report a problem on the [issues page](https://github.com/ricemath/ricemath-algebras/issues).
The source of this binding is in the [csharp folder](https://github.com/ricemath/ricemath-algebras/tree/main/csharp).

## Technical notes

The tests are a console program. They replay results of the C library, check the error values,
check that every function of the header has a method or a reason above, and call the methods from 4 threads.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
