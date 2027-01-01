// Package statementkit is a cgo binding over statementkit's C ABI.
//
// Build: cargo build --release -p statementkit-c. In-repo, the static
// library links from ../../target/release via ${SRCDIR}-relative flags.
// From the public module the library is absent (build artifacts are not
// in the module zip), so export CGO_LDFLAGS=-L<dir containing
// libstatementkit_c.a> when building. On macOS ld64 has no -Bstatic, so
// the archive is named by path: point a go.mod replace at a repository
// checkout whose target/release holds the library, or copy the archive
// to the path the directive names. The header ships in include/, kept
// byte-identical to the ABI header by a gate in scripts/bindings-test.sh.
package statementkit

/*
#cgo CFLAGS: -I${SRCDIR}/include
// GNU ld (linux, mingw-w64): -Bstatic picks the archive over the cdylib.
#cgo linux LDFLAGS: -L${SRCDIR}/../../target/release -Wl,-Bstatic -lstatementkit_c -Wl,-Bdynamic -lm -ldl -lpthread
#cgo windows LDFLAGS: -L${SRCDIR}/../../target/release -Wl,-Bstatic -lstatementkit_c -Wl,-Bdynamic -lkernel32 -lntdll -luserenv -lws2_32 -ldbghelp
// ld64 rejects -Bstatic, so the darwin archive is an explicit input path.
#cgo darwin LDFLAGS: -L${SRCDIR}/../../target/release ${SRCDIR}/../../target/release/libstatementkit_c.a -lSystem -lc -lm
#include "statementkit.h"
#include <stdlib.h>
*/
import "C"

import "errors"

var (
	ErrEmpty     = errors.New("statementkit: empty input")
	ErrInvalid   = errors.New("statementkit: invalid number")
	ErrPanic     = errors.New("statementkit: panic caught at the FFI boundary")
	ErrNullInput = errors.New("statementkit: null input")
)

// Version is the library version, e.g. "0.1.0".
func Version() string {
	return C.GoString(C.sk_version())
}
