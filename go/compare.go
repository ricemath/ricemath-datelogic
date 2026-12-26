package datelogic

// CompareFields compares two lists of six fields in order. It gives -1, 0 or 1. A list with
// another length fails with KindSetInvalidArguments (argument "left" or "right").
func CompareFields(left, right []int64) (int, error) {
	if len(left) != 6 {
		return 0, fail(KindSetInvalidArguments, "left")
	}
	if len(right) != 6 {
		return 0, fail(KindSetInvalidArguments, "right")
	}
	for i := range left {
		switch {
		case left[i] < right[i]:
			return -1, nil
		case left[i] > right[i]:
			return 1, nil
		}
	}
	return 0, nil
}

// ErrorFromCode gives the kind that has the code (for example "set/invalid-date"), and false for
// an unknown code.
func ErrorFromCode(code string) (Kind, bool) {
	for _, k := range allKinds {
		if string(k) == code {
			return k, true
		}
	}
	return "", false
}
