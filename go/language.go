package datelogic

import (
	"strconv"
	"strings"
	"unicode"
)

// WordTable holds the month and weekday names and the day-ordinal style of one language.
type WordTable struct {
	language string
	names    [][]string
}

var englishNames = [][]string{
	{"January", "Jan"}, {"February", "Feb"}, {"March", "Mar"}, {"April", "Apr"}, {"May", "May"},
	{"June", "Jun"}, {"July", "Jul"}, {"August", "Aug"}, {"September", "Sep", "Sept"},
	{"October", "Oct"}, {"November", "Nov"}, {"December", "Dec"},
	{"Monday", "Mon"}, {"Tuesday", "Tue"}, {"Wednesday", "Wed"}, {"Thursday", "Thu"},
	{"Friday", "Fri"}, {"Saturday", "Sat"}, {"Sunday", "Sun"},
}

// extraAliases are the names that the generated alias table does not hold.
var extraAliases = map[string]string{
	"danish": "danish", "dansk": "danish", "da": "danish", "da_dk": "danish",
	"norwegian": "norwegian", "norsk": "norwegian", "no": "norwegian", "nb": "norwegian",
	"nb_no": "norwegian", "no_no": "norwegian",
	"swedish": "swedish", "svenska": "swedish", "sv": "swedish", "sv_se": "swedish",
}

// NewWordTable gives the table of a language by name or code. English is the default table. It
// fails with KindSetUnknownOption (argument "language") for an unknown language.
func NewWordTable(language string) (WordTable, error) {
	key := strings.ReplaceAll(strings.ToLower(language), "-", "_")
	switch key {
	case "english", "en", "en_us", "en_gb":
		return WordTable{"english", englishNames}, nil
	}
	canon, ok := languageAliases[key]
	if !ok {
		canon, ok = extraAliases[key]
	}
	if !ok {
		return WordTable{}, fail(KindSetUnknownOption, "language")
	}
	return WordTable{canon, languageTables[canon]}, nil
}

// foldWord is the word without letter case, accents and typographic apostrophes.
func foldWord(word string) string {
	var b strings.Builder
	for _, r := range word {
		r = unicode.ToLower(r)
		if r >= 0x300 && r <= 0x36f {
			continue
		}
		switch r {
		case 'à', 'á', 'â', 'ä', 'ą':
			r = 'a'
		case 'è', 'é', 'ê', 'ë', 'ę':
			r = 'e'
		case 'ì', 'í', 'î', 'ï', 'ı':
			r = 'i'
		case 'ò', 'ó', 'ô', 'ö':
			r = 'o'
		case 'ù', 'ú', 'û', 'ü':
			r = 'u'
		case 'ç', 'ć', 'č':
			r = 'c'
		case 'ś', 'ş':
			r = 's'
		case 'ğ':
			r = 'g'
		case 'ł':
			r = 'l'
		case 'й':
			r = 'и'
		case 'ё':
			r = 'е'
		case 'ż', 'ź', 'ž':
			r = 'z'
		case 'ń', 'ñ':
			r = 'n'
		case '’':
			r = '\''
		}
		b.WriteRune(r)
	}
	return b.String()
}

// find gives the 1-based position of the name list in [from, from+n) that matches the word.
// A form that ends with a period is a spelling of the Go tables only; the Rust table has no
// final period, so such forms are skipped to keep the same results.
func (w WordTable) find(word string, from, n int) (int64, error) {
	folded := foldWord(word)
	for i := 0; i < n; i++ {
		for _, form := range w.names[from+i] {
			if strings.HasSuffix(form, ".") {
				continue
			}
			if foldWord(form) == folded {
				return int64(i + 1), nil
			}
		}
	}
	return 0, fail(KindParseUnrecognized, "word")
}

// MonthOf gives the month number (1 to 12) of a word, ignoring letter case. It fails with
// KindParseUnrecognized (argument "word") when the word is no month name.
func (w WordTable) MonthOf(word string) (int64, error) { return w.find(word, 0, 12) }

// WeekdayOf gives the ISO weekday number (1 Monday to 7 Sunday) of a word, ignoring letter case.
// It fails with KindParseUnrecognized (argument "word") when the word is no weekday name.
func (w WordTable) WeekdayOf(word string) (int64, error) { return w.find(word, 12, 7) }

var norwegianOrdinals = []string{
	"første", "andre", "tredje", "fjerde", "femte", "sjette", "syvende", "åttende", "niende",
	"tiende", "ellevte", "tolvte", "trettende", "fjortende", "femtende", "sekstende", "syttende",
	"attende", "nittende", "tjuende", "tjueførste", "tjueandre", "tjuetredje", "tjuefjerde",
	"tjuefemte", "tjuesjette", "tjuesyvende", "tjueåttende", "tjueniende", "trettiende",
	"trettiførste",
}

func turkishOrdinal(day int64) (string, bool) {
	ones := []string{"", "bir", "iki", "üç", "dört", "beş", "altı", "yedi", "sekiz", "dokuz"}
	var tens string
	switch {
	case day >= 1 && day <= 9:
	case day >= 10 && day <= 19:
		tens = "on"
	case day >= 20 && day <= 29:
		tens = "yirmi"
	case day == 30 || day == 31:
		tens = "otuz"
	default:
		return "", false
	}
	o := ones[day%10]
	switch {
	case tens == "":
		return o, true
	case o == "":
		return tens, true
	}
	return tens + " " + o, true
}

func englishOrdinal(day int64) string {
	suffix := "th"
	switch m := day % 100; {
	case m >= 11 && m <= 13:
	case day%10 == 1:
		suffix = "st"
	case day%10 == 2:
		suffix = "nd"
	case day%10 == 3:
		suffix = "rd"
	}
	return strconv.FormatInt(day, 10) + suffix
}

// Ordinal gives a day number written as the language writes it. A number outside 1 to 31 has no
// word form where the language uses words, and then gives the number with a period (Norwegian)
// or as a plain number (Turkish). The error is always nil.
func (w WordTable) Ordinal(n int64) (string, error) {
	d := strconv.FormatInt(n, 10)
	switch w.language {
	case "danish", "finnish", "german", "polish":
		return d + ".", nil
	case "norwegian":
		if n >= 1 && n <= 31 {
			return norwegianOrdinals[n-1], nil
		}
		return d + ".", nil
	case "swedish":
		letter := "e"
		if (n%10 == 1 || n%10 == 2) && n != 11 && n != 12 {
			letter = "a"
		}
		return d + ":" + letter, nil
	case "french":
		if n == 1 {
			return d + "er", nil
		}
		return d + "e", nil
	case "italian":
		return d + "o", nil
	case "catalan":
		s := map[int64]string{1: "er", 2: "n", 3: "r", 4: "t"}[n]
		if s == "" {
			s = "è"
		}
		return d + s, nil
	case "dutch":
		if n == 1 || n == 8 || n >= 20 {
			return d + "ste", nil
		}
		return d + "de", nil
	case "portuguese":
		return d + "º", nil
	case "romanian":
		return "a " + d + "-a", nil
	case "spanish":
		return d + "o", nil
	case "russian":
		return d, nil
	case "turkish":
		if s, ok := turkishOrdinal(n); ok {
			return s, nil
		}
		return d, nil
	}
	return englishOrdinal(n), nil
}
