package algebras

import (
	"errors"
	"math"
	"strings"
	"testing"

	"ricemath.com/algebras/internal/fixture"
)

// rotationReplay runs the rows of one function of rotation.tsv (or rotation_f32.tsv) in place.
func rotationReplay[T float32 | float64](t *testing.T, file, name string, call func([][]T) ([]T, error)) int {
	t.Helper()
	table := must(fixture.Read(replayPath(t, "repo:tests/fixtures/"+file)))
	rows := 0
	for _, row := range table.Rows {
		col := func(n string) string { return row[table.Col(n)] }
		if col("function") != name {
			continue
		}
		rows++
		y, e := call(floatArgs[T](col("args")))
		if e != nil {
			t.Fatalf("%s %s: %v", file, name, e)
		}
		report := report{}
		ok := checkValues(y, col, eps[T](), &report)
		if !ok && name == "from_axis_angle" {
			// A quaternion may differ in sign.
			flipped := mapped(y, func(v T) T { return -v })
			ok = checkValues(flipped, col, eps[T](), &report)
		}
		if !ok {
			t.Errorf("%s %s args=%s: got %v, want %s", file, name, col("args"), y, col("o"))
		}
	}
	return rows
}

func rotationReplays[T float32 | float64](t *testing.T, file string) {
	for _, f := range []struct {
		name string
		call func([][]T) ([]T, error)
		rows int
	}{
		{"rotation_to_matrix", func(a [][]T) ([]T, error) { y, e := RotationToMatrix([4]T(a[0])); return y[:], e }, 1},
		{"rotate", func(a [][]T) ([]T, error) { y, e := Rotate([4]T(a[0]), [3]T(a[1])); return y[:], e }, 1},
		{"from_axis_angle", func(a [][]T) ([]T, error) { y, e := FromAxisAngle([3]T(a[0]), a[1][0]); return y[:], e }, 16},
	} {
		if got := rotationReplay(t, file, f.name, f.call); got != f.rows {
			t.Errorf("%s %s: %d rows, want %d", file, f.name, got, f.rows)
		}
	}
}

func TestRotationReplays(t *testing.T) {
	t.Run("f64", func(t *testing.T) { rotationReplays[float64](t, "rotation.tsv") })
	t.Run("f32", func(t *testing.T) { rotationReplays[float32](t, "rotation_f32.tsv") })
}

func TestAngleBetweenSlerp(t *testing.T) {
	identity := [4]float64{1, 0, 0, 0}
	q := must(FromAxisAngle([3]float64{0, 0, 1}, 0.8))
	half := must(Slerp(identity, q, 0.5))
	if got := must(AngleBetween(identity, half)); math.Abs(got-0.4) > 1e-15 {
		t.Errorf("slerp half angle %v, want 0.4", got)
	}
	if got := must(AngleBetween(q, [4]float64{-q[0], -q[1], -q[2], -q[3]})); got > 1e-7 {
		t.Errorf("antipodal signs give angle %v", got)
	}
	minus := [4]float64{-q[0], -q[1], -q[2], -q[3]}
	if got := must(AngleBetween(q, must(Slerp(q, minus, 0.5)))); got > 1e-7 {
		t.Errorf("slerp of antipodal signs moved by %v", got)
	}
	if got := must(AngleBetween(identity, [4]float64{0, 1, 0, 0})); math.Abs(got-math.Pi) > 1e-15 {
		t.Errorf("half turn angle %v", got)
	}
	end := must(Slerp(identity, q, 1))
	for i := range end {
		if math.Abs(end[i]-q[i]) > 1e-15 {
			t.Errorf("slerp end %v, want %v", end, q)
		}
	}
	m := must(RotationToMatrix([4]float64{2, 0, 0, 0}))
	if m[0] != 1 || m[4] != 1 || m[8] != 1 || m[1] != 0 {
		t.Errorf("scaled identity gives %v", m)
	}
}

func TestRotationInvalidInputs(t *testing.T) {
	nan, zero := math.NaN(), [4]float64{}
	good := [4]float64{1, 0, 0, 0}
	invalid := map[string]error{}
	_, invalid["q"] = RotationToMatrix(zero)
	_, invalid["rotate-q"] = Rotate([4]float64{nan, 0, 0, 0}, [3]float64{})
	_, invalid["v"] = Rotate(good, [3]float64{0, math.Inf(1), 0})
	_, invalid["axis"] = FromAxisAngle([3]float64{}, 1)
	_, invalid["angle"] = FromAxisAngle([3]float64{1, 0, 0}, nan)
	_, invalid["a"] = AngleBetween(zero, good)
	_, invalid["b"] = AngleBetween(good, [4]float64{0, nan, 0, 0})
	_, invalid["slerp-a"] = Slerp(zero, good, 0.5)
	_, invalid["t"] = Slerp(good, good, 1.5)
	_, invalid["t-nan"] = Slerp(good, good, nan)
	for key, e := range invalid {
		var v *InvalidInputError
		want, _, _ := strings.Cut(key, "-")
		if len(want) > 1 && key == "slerp-a" {
			want = "a"
		}
		if key == "t-nan" {
			want = "t"
		}
		if key == "rotate-q" {
			want = "q"
		}
		if !errors.As(e, &v) || !errors.Is(e, ErrInvalidInput) || v.Name != want {
			t.Errorf("%s: got %v, want InvalidInputError %s", key, e, want)
		}
	}
	if _, e := RotationToMatrix([4]float64{1e308, 1e308, 0, 0}); e != nil && !errors.Is(e, ErrNoValue) {
		t.Errorf("large input: %v", e)
	}
}
