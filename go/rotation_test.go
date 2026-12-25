package algebras

import (
	"errors"
	"math"
	"strings"
	"testing"

	"ricemath.com/algebras/internal/fixture"
)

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

func rotationReplay[T float32 | float64](t *testing.T, file string) {
	table, err := fixture.Read("../tests/fixtures/" + file)
	if err != nil {
		t.Fatal(err)
	}
	if len(table.Rows) != 47 {
		t.Fatalf("rows %d", len(table.Rows))
	}
	col := func(n string) int { return table.Col(n) }
	for _, row := range table.Rows {
		name := row[col("function")]
		args := floatArgs[T](row[col("args")])
		var got []T
		var err error
		switch {
		case name == "from_rotation_vector":
			var q [4]T
			q, err = FromRotationVector([3]T(args[0]))
			got = q[:]
		case name == "mean_rotation":
			var q [4]T
			q, err = MeanRotation([][4]T{[4]T(args[0]), [4]T(args[1])}, args[2])
			got = q[:]
		case strings.HasPrefix(name, "from_euler_"):
			var q [4]T
			suffix := strings.TrimPrefix(name, "from_euler_")
			for i, o := range rotationOrders {
				if o == suffix {
					q, err = FromEuler([3]T(args[0]), EulerOrder(i))
				}
			}
			got = q[:]
		default:
			continue // rotate, rotation_to_matrix and from_axis_angle are not in this row
		}
		if err != nil {
			t.Fatalf("%s: %v", name, err)
		}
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
}

func TestRotationReplay(t *testing.T) {
	rotationReplay[float64](t, "rotation.tsv")
	rotationReplay[float32](t, "rotation_f32.tsv")
}

func TestRotationRoundTrips(t *testing.T) {
	seed := uint32(719)
	random := func() float64 {
		seed = seed*1664525 + 1013904223
		return float64(seed)/float64(math.MaxUint32)*2 - 1
	}
	for n := 0; n < 200; n++ {
		q0 := [4]float64{random(), random(), random(), random()}
		un, _ := rotUnit("q", q0[:])
		q := [4]float64(un)
		u, _ := rotUnit("q", q[:])
		m, err := RotationFromMatrix(([9]float64)(rotToMatrix(u)))
		if err != nil {
			t.Fatal(err)
		}
		rotationSame(t, q, m, 3e-14)
		axis, angle, err := ToAxisAngle(q)
		if err != nil {
			t.Fatal(err)
		}
		fromAxis, _ := rotFromAxisAngle(axis[:], angle)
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
	r, _ := FromRotationVector([3]float64{0.3, 0.2, 0.1})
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
