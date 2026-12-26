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
		rep := report{}
		ok := checkValues(y, col, eps[T](), &rep)
		if !ok && name == "from_axis_angle" {
			// A quaternion may differ in sign.
			flipped := mapped(y, func(v T) T { return -v })
			ok = checkValues(flipped, col, eps[T](), &rep)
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

func TestComposeUAndInverseRotationU(t *testing.T) {
	// Given a quarter turn about z and a covariance, when composed with the identity and inverted,
	// then the quaternion and covariance follow Ca + Ra Cb Ra^T and R^T C R.
	h := T64(math.Sqrt2 / 2)
	q, id := [4]float64{h, 0, 0, h}, [4]float64{1, 0, 0, 0}
	c := [9]float64{2, 0, 0, 0, 1, 0, 0, 0, 0.5}
	var zero [9]float64
	got, cov, e := ComposeU(q, zero, id, c)
	if e != nil || !closeTo(got[:], q[:]) || !closeTo(cov[:], []float64{1, 0, 0, 0, 2, 0, 0, 0, 0.5}) {
		t.Errorf("ComposeU: %v %v %v", got, cov, e)
	}
	inv, icov, e := InverseRotationU(q, c)
	if e != nil || !closeTo(inv[:], []float64{h, 0, 0, -h}) || !closeTo(icov[:], []float64{1, 0, 0, 0, 2, 0, 0, 0, 0.5}) {
		t.Errorf("InverseRotationU: %v %v %v", inv, icov, e)
	}
	g32, _, e := ComposeU([4]float32{1, 0, 0, 0}, [9]float32{}, [4]float32{0, 1, 0, 0}, [9]float32{})
	if e != nil || g32 != [4]float32{0, 1, 0, 0} {
		t.Errorf("ComposeU f32: %v %v", g32, e)
	}
}

func TestComposeUAndInverseRotationUInvalid(t *testing.T) {
	// Given invalid input, when called, then the error is InvalidInputError.
	id := [4]float64{1, 0, 0, 0}
	var zero [9]float64
	asym := [9]float64{1, 5, 0, 0, 1, 0, 0, 0, 1}
	neg := [9]float64{-1, 0, 0, 0, 1, 0, 0, 0, 1}
	for name, e := range map[string]error{
		"zero a":  second(ComposeU([4]float64{}, zero, id, zero)),
		"asym ca": second(ComposeU(id, asym, id, zero)),
		"neg cb":  second(ComposeU(id, zero, id, neg)),
		"nan b":   second(ComposeU(id, zero, [4]float64{math.NaN(), 0, 0, 0}, zero)),
		"zero q":  second(InverseRotationU([4]float64{}, zero)),
		"asym cq": second(InverseRotationU(id, asym)),
	} {
		if !errors.Is(e, ErrInvalidInput) {
			t.Errorf("%s: %v", name, e)
		}
	}
}

func second[A, B any](_ A, _ B, e error) error { return e }

func closeTo(a, b []float64) bool {
	const tol = 1e-12
	for i := range a {
		if math.Abs(a[i]-b[i]) > tol {
			return false
		}
	}
	return len(a) == len(b)
}

// T64 keeps the float64 type of a constant expression.
func T64(x float64) float64 { return x }

var rotationOrders = []string{"xyz", "xzy", "yxz", "yzx", "zxy", "zyx", "xyx", "xzx", "yxy", "yzy", "zxz", "zyz"}

func rotationSame[T float32 | float64](t *testing.T, a, b [4]T, bound float64) {
	t.Helper()
	plus, minus := 0.0, 0.0
	for i := range a {
		plus = math.Max(plus, math.Abs(float64(a[i])-float64(b[i])))
		minus = math.Max(minus, math.Abs(float64(a[i])+float64(b[i])))
	}
	if math.Min(plus, minus) > bound {
		t.Fatalf("%v != %v", a, b)
	}
}

func conversionReplay[T float32 | float64](t *testing.T, file string) {
	table, err := fixture.Read("testdata/fixtures/" + file)
	if err != nil {
		t.Fatal(err)
	}
	if len(table.Rows) != 47 {
		t.Fatalf("rows %d", len(table.Rows))
	}
	replayConversionRows[T](t, table)
}

func replayConversionRows[T float32 | float64](t *testing.T, table *fixture.Table) {
	t.Helper()
	col := func(n string) int { return table.Col(n) }
	for _, row := range table.Rows {
		name := row[col("function")]
		got, ok, err := replayCall[T](name, floatArgs[T](row[col("args")]))
		if !ok {
			continue // rotate, rotation_to_matrix and from_axis_angle are not in this row
		}
		if err != nil {
			t.Fatalf("%s: %v", name, err)
		}
		checkReplayRow(t, name, row, col, got)
	}
}

// replayCall runs the conversion that a table row names; ok is false for other rows.
func replayCall[T float32 | float64](name string, args [][]T) (got []T, ok bool, err error) {
	var q [4]T
	switch {
	case name == "from_rotation_vector":
		q, err = FromRotationVector([3]T(args[0]))
	case name == "mean_rotation":
		q, err = MeanRotation([][4]T{[4]T(args[0]), [4]T(args[1])}, args[2])
	case strings.HasPrefix(name, "from_euler_"):
		suffix := strings.TrimPrefix(name, "from_euler_")
		for i, o := range rotationOrders {
			if o == suffix {
				q, err = FromEuler([3]T(args[0]), EulerOrder(i))
			}
		}
	default:
		return nil, false, nil
	}
	return q[:], true, err
}

func checkReplayRow[T float32 | float64](t *testing.T, name string, row []string, col func(string) int, got []T) {
	t.Helper()
	for _, c := range []string{"o", "x"} {
		want := nums(row[col(c)])
		scales := nums(row[col("scale")])
		k := num(row[col("k")])
		sign := 1.0
		if len(got) == 4 {
			dot := 0.0
			for i := range got {
				dot += float64(got[i]) * want[i]
			}
			if dot < 0 {
				sign = -1
			}
		}
		for i := range got {
			if math.Abs(float64(got[i])*sign-want[i]) > k*eps[T]()*scales[i] {
				t.Fatalf("%s %s[%d]: %v want %v", name, c, i, got[i], want[i])
			}
		}
	}
}

func TestRotationReplay(t *testing.T) {
	conversionReplay[float64](t, "rotation.tsv")
	conversionReplay[float32](t, "rotation_f32.tsv")
}

func TestRotationRoundTrips(t *testing.T) {
	seed := uint32(719)
	random := func() float64 {
		seed = seed*1664525 + 1013904223
		return float64(seed)/float64(math.MaxUint32)*2 - 1
	}
	for n := 0; n < 200; n++ {
		q0 := [4]float64{random(), random(), random(), random()}
		un := must(cvUnit("q", q0[:]))
		q := [4]float64(un)
		u := must(cvUnit("q", q[:]))
		m, err := RotationFromMatrix([9]float64(rotToMatrix(u)))
		if err != nil {
			t.Fatal(err)
		}
		rotationSame(t, q, m, 3e-14)
		axis, angle, err := ToAxisAngle(q)
		if err != nil {
			t.Fatal(err)
		}
		fromAxis := must(rotFromAxisAngle(axis[:], angle))
		rotationSame(t, q, [4]float64(fromAxis), 3e-14)
		v, err := ToRotationVector(q)
		if err != nil {
			t.Fatal(err)
		}
		fv, err := FromRotationVector(v)
		if err != nil {
			t.Fatal(err)
		}
		rotationSame(t, q, fv, 3e-14)
		for o := EulerXYZ; o <= EulerZYZ; o++ {
			angles, locked, err := ToEuler(q, o)
			if err != nil || locked {
				t.Fatalf("order %d: %v %v", o, err, locked)
			}
			fe, err := FromEuler(angles, o)
			if err != nil {
				t.Fatal(err)
			}
			rotationSame(t, q, fe, 4e-14)
		}
	}
}

func TestRotationGimbalLockAndMean(t *testing.T) {
	q, err := FromEuler([3]float64{0.7, math.Pi / 2, -0.4}, EulerXYZ)
	if err != nil {
		t.Fatal(err)
	}
	angles, locked, err := ToEuler(q, EulerXYZ)
	if err != nil || !locked || angles[2] != 0 {
		t.Fatalf("%v %v %v", angles, locked, err)
	}
	r := must(FromRotationVector([3]float64{0.3, 0.2, 0.1}))
	neg := [4]float64{-r[0], -r[1], -r[2], -r[3]}
	m, err := MeanRotation([][4]float64{r, neg}, []float64{1, 2})
	if err != nil {
		t.Fatal(err)
	}
	rotationSame(t, r, m, 2e-14)
}

func TestRotationInvalidInput(t *testing.T) {
	nan := math.NaN()
	var in *InvalidInputError
	_, err := RotationFromMatrix([9]float64{2, 0, 0, 0, 1, 0, 0, 0, 1})
	if !errors.As(err, &in) || in.Name != "matrix" {
		t.Fatalf("matrix: %v", err)
	}
	if _, _, err = ToAxisAngle([4]float64{}); !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("zero quaternion: %v", err)
	}
	if _, err = FromRotationVector([3]float64{nan, 0, 0}); !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("nan vector: %v", err)
	}
	if _, err = ToRotationVector([4]float64{0, 0, 0, 0}); !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("zero: %v", err)
	}
	if _, err = FromEuler([3]float64{0, 0, 0}, EulerOrder(99)); !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("order: %v", err)
	}
	if _, _, err = ToEuler([4]float64{1, nan, 0, 0}, EulerXYZ); !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("euler: %v", err)
	}
	if _, err = MeanRotation[float64](nil, nil); !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("mean: %v", err)
	}
	if _, err = MeanRotation([][4]float64{{1, 0, 0, 0}}, []float64{-1}); !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("weights: %v", err)
	}
}
