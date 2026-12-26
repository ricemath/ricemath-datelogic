package datelogic

// CalcMode is the way a difference between two instants is split into fields.
type CalcMode int

// The calculation modes.
const (
	// CalcExact uses hours, minutes and seconds of calendar time.
	CalcExact CalcMode = iota
	// CalcSemi uses weeks, days and the clock of calendar time.
	CalcSemi
	// CalcApprox uses years and months, then weeks, days and the clock.
	CalcApprox
	// CalcBusiness uses days and the clock of working time.
	CalcBusiness
	// CalcBusinessSemi uses weeks, days and the clock of working time.
	CalcBusinessSemi
	// CalcBusinessApprox uses years and months, then weeks, days and the clock of working time.
	CalcBusinessApprox
)

// CalcModeFromName gives the mode of a lower case name: exact, semi, approx, business, bsemi,
// bapprox. It gives false for any other name.
func CalcModeFromName(name string) (CalcMode, bool) {
	switch name {
	case "exact":
		return CalcExact, true
	case "semi":
		return CalcSemi, true
	case "approx":
		return CalcApprox, true
	case "business":
		return CalcBusiness, true
	case "bsemi":
		return CalcBusinessSemi, true
	case "bapprox":
		return CalcBusinessApprox, true
	}
	return 0, false
}
