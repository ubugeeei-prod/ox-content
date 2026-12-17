package main

// #include "ox_content.h"
import "C"
import (
	"encoding/json"
	"fmt"
	"unsafe"
)

func main() {
	source := []byte("# Go")
	result := C.ox_content_parse((*C.uint8_t)(unsafe.Pointer(unsafe.SliceData(source))), C.size_t(len(source)), 0)
	defer C.ox_content_free(result)
	if result.status != C.OX_OK {
		panic(result.status)
	}
	ast := unsafe.Slice((*byte)(unsafe.Pointer(result.data)), int(result.len))
	if !json.Valid(ast) {
		panic("invalid MDAST")
	}
	fmt.Println(string(ast))
	docs := []byte(`[{"id":"guide","url":"/guide","source":"# Heading"}]`)
	index := C.ox_content_index_build((*C.uint8_t)(unsafe.Pointer(unsafe.SliceData(docs))), C.size_t(len(docs)), 0)
	defer C.ox_content_index_free(index)
	query := []byte("head")
	hits := C.ox_content_search(index, (*C.uint8_t)(unsafe.Pointer(unsafe.SliceData(query))), 4, 1, C.OX_SEARCH_PREFIX)
	defer C.ox_content_free(hits)
	if hits.status != C.OX_OK || hits.len <= 2 {
		panic("search failed")
	}
}
