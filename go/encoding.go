package datelogic

import (
	"bytes"
	"strings"
	"unicode/utf16"
	"unicode/utf8"
)

func canonicalEncoding(name string) string {
	n := strings.ToLower(strings.TrimSpace(name))
	switch n {
	case "utf8":
		return "utf-8"
	case "us-ascii":
		return "ascii"
	case "latin1":
		return "iso-8859-1"
	case "windows-1250", "windows-1251", "windows-1252", "windows-1254":
		return "cp" + n[len("windows-"):]
	case "shift_jis", "shift-jis", "sjis":
		return "shiftjis"
	}
	return n
}

// EncodingIsKnown tells whether the library can decode the encoding name (case does not matter).
func EncodingIsKnown(name string) bool {
	n := canonicalEncoding(name)
	switch n {
	case "utf-8", "ascii", "utf-16", "utf-16le", "utf-16be", "utf-32", "shiftjis":
		return true
	}
	_, ok := encodingTables[n]
	return ok
}

func decodeUTF16(b []byte, big bool) (string, bool) {
	if len(b)%2 != 0 {
		return "", false
	}
	units := make([]uint16, 0, len(b)/2)
	for i := 0; i < len(b); i += 2 {
		if big {
			units = append(units, uint16(b[i])<<8|uint16(b[i+1]))
		} else {
			units = append(units, uint16(b[i+1])<<8|uint16(b[i]))
		}
	}
	var sb strings.Builder
	for i := 0; i < len(units); i++ {
		u := units[i]
		switch {
		case u >= 0xD800 && u < 0xDC00:
			if i+1 >= len(units) || units[i+1] < 0xDC00 || units[i+1] > 0xDFFF {
				return "", false
			}
			sb.WriteRune(utf16.DecodeRune(rune(u), rune(units[i+1])))
			i++
		case u >= 0xDC00 && u <= 0xDFFF:
			return "", false
		default:
			sb.WriteRune(rune(u))
		}
	}
	return sb.String(), true
}

func decodeUTF32(b []byte, big bool) (string, bool) {
	if len(b)%4 != 0 {
		return "", false
	}
	var sb strings.Builder
	for i := 0; i < len(b); i += 4 {
		var v uint32
		if big {
			v = uint32(b[i])<<24 | uint32(b[i+1])<<16 | uint32(b[i+2])<<8 | uint32(b[i+3])
		} else {
			v = uint32(b[i+3])<<24 | uint32(b[i+2])<<16 | uint32(b[i+1])<<8 | uint32(b[i])
		}
		if v > 0x10FFFF || (v >= 0xD800 && v <= 0xDFFF) {
			return "", false
		}
		sb.WriteRune(rune(v))
	}
	return sb.String(), true
}

func isASCII(b []byte) bool {
	for _, c := range b {
		if c >= 0x80 {
			return false
		}
	}
	return true
}

// EncodingDecode decodes bytes under the named encoding, strictly. It gives false when the name
// is unknown or the bytes are not valid in it.
func EncodingDecode(name string, data []byte) (string, bool) {
	n := canonicalEncoding(name)
	switch n {
	case "utf-8":
		if !utf8.Valid(data) || bytes.HasPrefix(data, []byte{0xEF, 0xBB, 0xBF}) {
			return "", false
		}
		return string(data), true
	case "ascii", "shiftjis":
		if !isASCII(data) {
			return "", false
		}
		return string(data), true
	case "utf-16":
		if len(data) >= 2 && data[0] == 0xFF && data[1] == 0xFE {
			return decodeUTF16(data[2:], false)
		}
		if len(data) >= 2 && data[0] == 0xFE && data[1] == 0xFF {
			return decodeUTF16(data[2:], true)
		}
		return "", false
	case "utf-16le":
		return decodeUTF16(data, false)
	case "utf-16be":
		return decodeUTF16(data, true)
	case "utf-32":
		if len(data) >= 4 && data[0] == 0xFF && data[1] == 0xFE && data[2] == 0 && data[3] == 0 {
			return decodeUTF32(data[4:], false)
		}
		if len(data) >= 4 && data[0] == 0 && data[1] == 0 && data[2] == 0xFE && data[3] == 0xFF {
			return decodeUTF32(data[4:], true)
		}
		return "", false
	}
	table, ok := encodingTables[n]
	if !ok {
		return "", false
	}
	var sb strings.Builder
	for _, c := range data {
		if c < 0x80 {
			sb.WriteRune(rune(c))
			continue
		}
		r := table[c-0x80]
		if r == 0xFFFF {
			return "", false
		}
		sb.WriteRune(rune(r))
	}
	return sb.String(), true
}

// EncodingAutoCandidates gives the encodings a language tries after UTF-8, in order. The language
// is a name or a code (case does not matter). An unknown language tries none.
func EncodingAutoCandidates(language string) []string {
	switch strings.ToLower(strings.TrimSpace(language)) {
	case "catalan", "ca", "danish", "da", "dutch", "nl", "finnish", "fi", "french", "fr",
		"german", "de", "italian", "it", "norwegian", "no", "nb", "portuguese", "pt",
		"spanish", "es", "swedish", "sv":
		return []string{"iso-8859-1", "iso-8859-15", "cp1252"}
	case "polish", "pl", "romanian", "ro":
		return []string{"iso-8859-2"}
	case "russian", "ru":
		return []string{"koi8-r", "cp1251", "iso-8859-5"}
	case "turkish", "tr":
		return []string{"iso-8859-9"}
	}
	return nil
}
