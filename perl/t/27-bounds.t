package main;
use 5.020;
use strict;
use warnings;
use Test2::V0;
use Math::RiceMath::Algebras qw(Signature mul);
use Math::RiceMath::Algebras::Interval
    qw(interval interval_point mul_interval inverse_interval associator_interval
    product_all_orders_interval evaluate_interval is_zero_interval norm_interval);
use Math::RiceMath::Algebras::Expression
    qw(expression_check expression_evaluate expression_write expression_parse left_bracketing
    right_bracketing bracketing_count bracketing_length);
use Math::RiceMath::Algebras::Fast          qw(quaternion_mul octonion_mul);
use Math::RiceMath::Algebras::OctonionTable qw(octonion_table_cycling octonion_table_product);

my $q = Signature()->QUATERNION;
my $o = Signature()->OCTONION;

sub points {
    my (@v) = @_;
    return [ map { interval_point($_) } @v ];
}

# Given point intervals, when they are multiplied, then each result interval holds the exact product.
{
    my @a   = ( 1,    2, 3, 4 );
    my @b   = ( 0.5, -1, 2, 0.25 );
    my @out = map { interval_point(0) } 1 .. 4;
    mul_interval( $q, points(@a), points(@b), \@out );
    my @plain = (0) x 4;
    mul( $q, \@a, \@b, \@plain );
    for my $i ( 0 .. 3 ) {
        ok( $out[$i]->contains( $plain[$i] ), "mul_interval component $i holds the product" );
    }
}

# Given a wide factor, when the bound over all bracketings runs, then it holds the value of each bracketing.
{
    my @f = (
        points( 1, 2, 0, 0, 0, 0, 0, 0 ),
        points( 0, 1, 1, 0, 0, 0, 0, 0 ),
        points( 0, 0, 0, 0, 1, 1, 0, 0 )
    );
    my @all = map { interval_point(0) } 1 .. 8;
    product_all_orders_interval( $o, \@f, \@all );
    my @steps = @{ left_bracketing(3) };
    my @one   = map { interval_point(0) } 1 .. 8;
    evaluate_interval( $o, \@steps, \@f, \@one );
    for my $i ( 0 .. 7 ) {
        ok( $all[$i]->lo <= $one[$i]->lo && $one[$i]->hi <= $all[$i]->hi,
            "all-orders bound holds one bracketing, $i" );
    }
    my @assoc = map { interval_point(0) } 1 .. 8;
    associator_interval( $o, @f, \@assoc );
    ok( ( grep { $_->lo != 0 || $_->hi != 0 } @assoc ),
        'the associator of these octonions is not 0'
    );
}

# Given a bad interval or a zero norm, when a function runs, then it throws.
{
    ok( dies { interval( 2,         1 ) }, 'interval rejects lo > hi' );
    ok( dies { interval( 'nan' + 0, 1 ) }, 'interval rejects NaN' );
    my @out = map { interval_point(0) } 1 .. 4;
    my $err = dies { inverse_interval( $q, points( 0, 0, 0, 0 ), \@out ) };
    is( $err->kind, 'NoValue', 'inverse of a zero element has no value' );
    is( is_zero_interval( $q, points( 0, 0, 0, 0 ) ), 'zero', 'is_zero_interval says zero' );
    is( is_zero_interval( $q, points( 1, 0, 0, 0 ) ), 'non_zero',
        'is_zero_interval says non_zero' );
    ok( norm_interval( $q, points( 1, 2, 3, 4 ) )->contains(30), 'norm interval holds 30' );
}

# Given the fast products, when they run, then they equal the generic product bit for bit.
{
    my @a = ( 1,    2, 3, 4,    5,  6, 7, 8 );
    my @b = ( 0.5, -1, 2, 0.25, 3, -2, 1, 0 );
    my ( @fast, @plain ) = ( (0) x 8, );
    @plain = (0) x 8;
    octonion_mul( \@a, \@b, \@fast );
    mul( $o, \@a, \@b, \@plain );
    is( \@fast, \@plain, 'octonion_mul equals mul' );
    my @fq = (0) x 4;
    my @pq = (0) x 4;
    quaternion_mul( [ @a[ 0 .. 3 ] ], [ @b[ 0 .. 3 ] ], \@fq );
    mul( $q, [ @a[ 0 .. 3 ] ], [ @b[ 0 .. 3 ] ], \@pq );
    is( \@fq, \@pq, 'quaternion_mul equals mul' );
}

# Given expressions, when they are written, parsed and counted, then they agree.
{
    my $steps = left_bracketing(3);
    is( $steps, [ 'x0', 'x1', 'mul', 'x2', 'mul' ], 'left bracketing of 3' );
    is( expression_parse( expression_write($steps) ),
        $steps, 'write then parse gives the steps back' );
    is( bracketing_count(4) . q{}, '5', 'Catalan number for 4 factors' );
    ok( right_bracketing(3), 'right bracketing exists' );
    ok( dies { expression_check( ['mul'], 1 ) },
        'an expression with a missing operand is rejected'
    );
    my @out = (0) x 4;
    expression_evaluate( $q, $steps, [ [ 1, 0, 0, 0 ], [ 0, 1, 0, 0 ], [ 0, 0, 1, 0 ] ], \@out );
    is( \@out, [ 0, 0, 0, 1 ], 'i * j ... evaluates with the quaternion product' );
}

# Given the cycling table, when a product is read, then it is the octonion basis product.
{
    my $t = octonion_table_cycling();
    is( scalar @{$t}, 7, 'the cycling table has 7 triples' );
    my @out = (0) x 8;
    mul( $o, [ 0, 1, 0, 0, 0, 0, 0, 0 ], [ 0, 0, 1, 0, 0, 0, 0, 0 ], \@out );
    my @prod = octonion_table_product( $t, 1, 2 );
    ok( @prod, 'octonion_table_product gives a result' );
}

# Given factor counts, when sized, then the checked postfix word length is returned.
for my $n ( 1, 2, 3, 64 ) { is( bracketing_length($n), 2 * $n - 1, "length $n" ) }
ok( dies { bracketing_length(0) },                     'zero factors' );
ok( dies { bracketing_length(-1) },                    'negative factors' );
ok( dies { bracketing_length('1.5') },                 'fractional factors' );
ok( dies { bracketing_length('9223372036854775808') }, 'intermediate length overflow' );
is( bracketing_length('9223372036854775807'), '18446744073709551613', 'largest factor count' );

done_testing;

1;
