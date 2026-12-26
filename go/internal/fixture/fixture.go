// Package fixture reads the reference data of the repository (spec/features/ and the other
// reference files) in place. It never copies a file.
package fixture

import (
	"errors"
	"os"
	"path/filepath"
	"sort"
)

// Root finds the repository root: the nearest folder above the working directory that holds
// spec/features.
func Root() (string, error) {
	dir, err := os.Getwd()
	if err != nil {
		return "", err
	}
	for {
		if st, e := os.Stat(filepath.Join(dir, "spec", "features")); e == nil && st.IsDir() {
			return dir, nil
		}
		parent := filepath.Dir(dir)
		if parent == dir {
			return "", errors.New("fixture: no spec/features above the working directory")
		}
		dir = parent
	}
}

// Path gives the absolute path of a reference file, for example "spec/features/x/y.feature".
func Path(rel string) (string, error) {
	root, err := Root()
	if err != nil {
		return "", err
	}
	return filepath.Join(root, filepath.FromSlash(rel)), nil
}

// Read gives the bytes of a reference file, read in place.
func Read(rel string) ([]byte, error) {
	p, err := Path(rel)
	if err != nil {
		return nil, err
	}
	return os.ReadFile(p)
}

// Features lists the feature files under spec/features/ as paths relative to the root, sorted.
func Features() ([]string, error) {
	root, err := Root()
	if err != nil {
		return nil, err
	}
	found, err := filepath.Glob(filepath.Join(root, "spec", "features", "*", "*.feature"))
	if err != nil {
		return nil, err
	}
	for i, f := range found {
		rel, _ := filepath.Rel(root, f)
		found[i] = filepath.ToSlash(rel)
	}
	sort.Strings(found)
	return found, nil
}
