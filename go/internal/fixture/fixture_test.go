package fixture

import (
	"bytes"
	"os"
	"path/filepath"
	"strings"
	"testing"
)

func TestReadsFeatureFileInPlace(t *testing.T) {
	list, err := Features()
	if err != nil || len(list) == 0 {
		t.Fatalf("no feature files: %v", err)
	}
	p, err := Path(list[0])
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(filepath.ToSlash(p), "/spec/features/") {
		t.Fatalf("path %s is not in spec/features", p)
	}
	got, err := Read(list[0])
	if err != nil {
		t.Fatal(err)
	}
	want, _ := os.ReadFile(p)
	if !bytes.Equal(got, want) || len(got) == 0 {
		t.Fatal("content differs from the file in place")
	}
}

func TestNoCopyInGoFolder(t *testing.T) {
	root, _ := Root()
	var copies []string
	_ = filepath.WalkDir(filepath.Join(root, "go"), func(p string, d os.DirEntry, _ error) error {
		if strings.HasSuffix(p, ".feature") {
			copies = append(copies, p)
		}
		return nil
	})
	if len(copies) != 0 {
		t.Fatalf("copied feature files: %v", copies)
	}
}
