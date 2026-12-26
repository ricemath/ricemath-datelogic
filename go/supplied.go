package datelogic

import "strings"

func allDigits(s string) bool {
	if s == "" {
		return false
	}
	for i := 0; i < len(s); i++ {
		if s[i] < '0' || s[i] > '9' {
			return false
		}
	}
	return true
}

// DateTextFlags gives the month and day flags of a date text: whether the text supplies them.
func DateTextFlags(text string) ([2]bool, error) {
	t := strings.TrimSpace(text)
	if strings.ContainsAny(t, "Ww") || strings.HasPrefix(t, "---") {
		return [2]bool{true, true}, nil
	}
	if rest, ok := strings.CutPrefix(t, "--"); ok {
		return [2]bool{true, strings.Contains(rest, "-")}, nil
	}
	if t != "" && strings.Trim(t, "0123456789-") == "" {
		parts := strings.Split(t, "-")
		switch {
		case len(parts) == 1 && len(parts[0]) == 4:
			return [2]bool{false, false}, nil
		case len(parts) == 2 && len(parts[1]) == 3:
			return [2]bool{true, true}, nil
		case len(parts) == 2:
			return [2]bool{true, false}, nil
		}
	}
	return [2]bool{true, true}, nil
}

// TimeTextFlags gives the hour, minute and second flags of a text that has a time of day.
func TimeTextFlags(text string) ([3]bool, error) {
	all := [3]bool{true, true, true}
	chunks := strings.Fields(text)
	for _, chunk := range chunks {
		lower := strings.ToLower(chunk)
		if lower == "noon" || lower == "midnight" {
			return all, nil
		}
		clock := chunk
		if at := strings.Index(chunk, "T"); at >= 0 && strings.Contains(chunk, ":") {
			clock = chunk[at+1:]
		}
		if strings.Contains(clock, ":") {
			end := strings.IndexFunc(clock, func(c rune) bool { return !(c >= '0' && c <= '9' || c == ':') })
			if end < 0 {
				end = len(clock)
			}
			if strings.HasPrefix(clock[end:], ".") || strings.HasPrefix(clock[end:], ",") {
				return all, nil
			}
			return [3]bool{true, true, len(strings.Split(clock[:end], ":")) >= 3}, nil
		}
	}
	for _, chunk := range chunks {
		lower := strings.ToLower(chunk)
		digits := strings.TrimSuffix(strings.TrimSuffix(lower, "am"), "pm")
		if allDigits(digits) && len(digits) <= 2 && (len(digits) != len(lower) || len(chunks) > 1) {
			return [3]bool{true, false, false}, nil
		}
	}
	if len(chunks) == 1 && allDigits(chunks[0]) {
		switch len(chunks[0]) {
		case 2:
			return [3]bool{true, false, false}, nil
		case 4:
			return [3]bool{true, true, false}, nil
		}
	}
	return all, nil
}
