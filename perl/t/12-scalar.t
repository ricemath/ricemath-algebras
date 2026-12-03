package main;

use 5.020;
use strict;
use warnings;

use Test2::V0;
use File::Basename qw(dirname);
use File::Spec;
use lib File::Spec->catdir( dirname(__FILE__), 'lib' );

use Fixture qw(read_table rows_of num nums exact sig_gammas within_bound bound_of close_to eps);
use Math::RiceMath::Algebras qw(invalid no_value overflow fit scalar_type);

my $i64_max = '9223372036854775807';
my $i64_min = '-9223372036854775808';
my ( $int, $f32, $f64 ) = map { scalar_type($_) } qw(i64 f32 f64);

# The edge inputs of the Rust unit tests of src/scalar.rs: checked_operations.
is( $int->checked_add( $i64_max, 1 ),        undef, 'i64 add overflow gives none' );
is( $int->checked_sub( $i64_min, 1 ),        undef, 'i64 sub overflow gives none' );
is( $int->checked_mul( 2**40, 2**30 ),       undef, 'i64 mul overflow gives none' );
is( $int->checked_neg($i64_min),             undef, 'i64 neg of the minimum gives none' );
is( $int->checked_mul( 6, 7 ),               42,    'i64 mul 6 * 7' );
is( $int->checked_add( $i64_max, 0 ),        $i64_max, 'the digits of the maximum stay exact' );
is( $int->checked_sub( -1, $i64_max ),       $i64_min, 'the digits of the minimum stay exact' );
is( $f64->checked_mul( $f64->constant('max'), 2.0 ), undef, 'f64 overflow gives none' );
is( $f32->checked_add( $f32->constant('max'), $f32->constant('max') ), undef, 'f32 overflow' );
is( $f64->checked_sub( 1.5, 0.5 ),           1.0,   'f64 sub' );
is( $f32->checked_neg(2.0),                  -2.0,  'f32 neg' );
ok( $int->is_valid($i64_min) && $f64->is_valid(1.0), 'valid values' );
my $inf = 9**9**9;
ok( !$f64->is_valid( $inf - $inf ) && !$f32->is_valid($inf), 'NaN and infinity are not valid' );
is( $int->from_sign(-1),                        -1,  'from_sign for i64' );
is( $f64->from_sign(1),                         1.0, 'from_sign for f64' );
is( $int->zero + $int->one,                     1,   'zero + one' );

# The error class of an overflow (the Rust NoValue).
my $caught = dies { $int->add( $i64_max, 1 ) };
isa_ok( $caught, ['Math::RiceMath::Algebras::Error::NoValue'], 'overflow throws NoValue' );
is( $caught->kind, 'NoValue', 'kind of the overflow error' );
is(
    "$caught",
    'no value: the result or an intermediate value does not fit the scalar type',
    'the text of the Rust Display'
);
is( $int->mul( 6, 7 ), 42, 'the throwing form gives the value' );
is( dies { fit(undef) }, object { prop blessed => 'Math::RiceMath::Algebras::Error::NoValue'; }, 'fit' );
is( fit(5), 5, 'fit passes a value' );
is( overflow()->kind, 'NoValue', 'overflow is a NoValue' );

# The error classes and their text.
my $bad = invalid( 'gamma', 'must be -1, 0 or 1' );
isa_ok( $bad, ['Math::RiceMath::Algebras::Error'], 'InvalidInput is an Error' );
is( $bad->kind, 'InvalidInput', 'InvalidInput kind' );
is( $bad->name, 'gamma',        'InvalidInput name' );
is( "$bad", 'invalid input gamma: must be -1, 0 or 1', 'InvalidInput Display text' );
is( "" . no_value('norm is 0'), 'no value: norm is 0', 'NoValue Display text' );
is( dies { $bad->throw }, $bad, 'throw dies with the object' );
isa_ok(
    dies { Math::RiceMath::Algebras::Error::NoValue->throw( reason => 'x' ) },
    ['Math::RiceMath::Algebras::Error::NoValue'],
    'class method throw'
);
isa_ok( dies { scalar_type('i32') }, ['Math::RiceMath::Algebras::Error::InvalidInput'], 'bad kind' );
is( dies { scalar_type('i32') }->name, 'kind', 'the name of the bad argument' );

# libm_functions_are_used.
is( $f64->elementary( sqrt   => 4.0 ),        2.0,    'sqrt f64' );
is( $f32->elementary( sqrt   => 9.0 ),        3.0,    'sqrt f32' );
is( $f64->elementary( exp    => 0.0 ),        1.0,    'exp' );
is( $f32->elementary( ln     => 1.0 ),        0.0,    'ln' );
is( $f64->elementary( hypot  => 3.0, 4.0 ),   5.0,    'hypot' );
is( $f64->elementary( scale2 => 1.5, 3 ),     12.0,   'scale2' );
is( $f32->exponent(12.0),                     3,      'exponent' );
is( $f64->elementary( atan2  => 0.0, 1.0 ),   0.0,    'atan2' );
is( $f64->elementary( powf   => 2.0, 10.0 ),  1024.0, 'powf' );
is( $f64->elementary( cosh   => 0.0 ) * $f64->elementary( cos => 0.0 ), 1.0, 'cos * cosh' );
is(
    $f64->elementary( exp_m1 => 0.0 ) + $f64->elementary( ln_1p => 0.0 ) + $f64->elementary( sinh => 0.0 ),
    0.0,
    'exp_m1 + ln_1p + sinh'
);
is( $f32->elementary( atan => 0.0 ) + $f32->elementary( atanh => 0.0 ) + $f32->elementary( tan => 0.0 ),
    0.0, 'atan + atanh + tan' );
is( $f32->elementary( sin => 0.0 ) + $f32->elementary( tanh => 0.0 ), 0.0, 'sin + tanh' );
isa_ok( dies { $f64->elementary( nope => 1 ) }, ['Math::RiceMath::Algebras::Error::InvalidInput'], 'unknown function' );

# conversions_and_constants.
is( $f32->from_f64(0.5),                     0.5,  'from_f64 f32' );
is( $f32->from_f64(0.1) != 0.1,              1,    'f32 rounds to binary32' );
is( $f32->to_f64(0.5),                       0.5,  'to_f64' );
is( $f64->constant('mantissa_digits'),       53,   'f64 mantissa digits' );
is( $f32->constant('mantissa_digits'),       24,   'f32 mantissa digits' );
is( $f32->constant('epsilon'),               2**-23, 'f32 epsilon' );
is( $f64->constant('half') * $f64->constant('two'), 1.0, 'half * two' );
is( $f64->constant('max'),                   1.7976931348623157e308, 'f64 max' );
is( $f32->constant('min_positive'),          2**-126, 'f32 min positive' );
is( $f64->constant('pi'),                    4 * atan2( 1, 1 ), 'pi' );
is( $f32->elementary( abs => -2.5 ),         2.5,  'abs' );
ok( $f64->is_finite(1.0) && !$f32->is_finite( $inf - $inf ), 'is_finite' );
isa_ok( dies { $int->constant('pi') }, ['Math::RiceMath::Algebras::Error::InvalidInput'], 'i64 has no pi' );

# The fixture reader: row counts of the manifest; scalar has no function rows of its own.
my %want = ( 'exact.tsv' => 1387, 'values.tsv' => 982, 'values_f32.tsv' => 971 );
my $replayed = 0;
for my $file ( sort keys %want ) {
    my $rows = read_table($file);
    is( scalar @{$rows}, $want{$file}, "$file: the number of rows" );
    is( scalar @{ rows_of( $rows, 'scalar' ) }, 0, "$file: the scalar module has no function rows" );
    for my $row ( @{$rows} ) {
        my $error = $row->{error};
        next if $error eq q{-};
        my ( $class, $name ) = $error =~ /\A(InvalidInput|NoValue)(?::(\w+))?\z/xms;
        my $got = $class eq 'NoValue' ? no_value('x') : invalid( $name, 'x' );
        $replayed++ if $got->kind eq $class;
    }
}
ok( $replayed > 0, "the error column maps to the error classes ($replayed rows)" );

# The reader and the tolerance checks.
ok( num('nan') != num('nan'), 'nan parses' );
is( num('inf'),         9**9**9, 'inf parses' );
is( num('-'),           undef,   'a dash is none' );
is( nums('-'),          [],      'nums of a dash' );
is( nums('1.5;-2'),     [ 1.5, -2 ], 'nums' );
is( exact('1;-2'),      [ 1, -2 ], 'exact' );
is( sig_gammas('2:-1,-1'), [ -1, -1 ], 'signature' );
is( sig_gammas('0:'),   [],      'the reals' );
ok( within_bound( 1, 2 ) && !within_bound( 'nan', 1 ), 'within_bound' );
is( bound_of( [2.0], 3, 4.0, 0.5 ), 4.0, 'bound_of uses the first scale for every component' );
ok( eps('f32') > eps('f64'), 'eps' );
ok( close_to( 1.0, 1.0, 0.0, 'f64' ), 'close_to' );

done_testing;

1;
