package datelogic

import "testing"

func TestCalcModeFromName(t *testing.T) {
	names := []string{"exact", "semi", "approx", "business", "bsemi", "bapprox"}
	for i, n := range names {
		m, ok := CalcModeFromName(n)
		if !ok || int(m) != i {
			t.Errorf("%s: got %d %v", n, m, ok)
		}
	}
	for _, n := range []string{"", "Exact", "bogus", " semi"} {
		if _, ok := CalcModeFromName(n); ok {
			t.Errorf("%q accepted", n)
		}
	}
}
