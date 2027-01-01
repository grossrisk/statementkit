//go:build windows && arm64

package statementkit

/*
// The aarch64-pc-windows-gnullvm (llvm-mingw) staticlib needs libunwind;
// the x86_64-pc-windows-gnu (mingw-w64) staticlib does not.
#cgo windows LDFLAGS: -lunwind
*/
import "C"
