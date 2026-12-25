package main;
use 5.020;
## no critic (ErrorHandling::RequireCheckingReturnValueOfEval) -- The tests read `$@` after `eval`.
## no critic (ControlStructures::ProhibitCascadingIfElse) -- Fixture kind dispatch is a flat list.
use strict;
use warnings;
use Test2::V0;
use File::Basename qw(dirname);
use File::Spec;
use lib File::Spec->catdir( dirname(__FILE__), 'lib' );
use Fixture                                qw(read_table);
use Math::RiceMath::Algebras::Integral     qw(is_hurwitz is_integral_octonion hurwitz_mul
    hurwitz_norm integral_octonion_mul octonion_norm hurwitz_count octonion_count hurwitz_for_each
    octonion_for_each hurwitz_unit octonion_unit hurwitz_nearest hurwitz_nearest_exact
    octonion_nearest octonion_nearest_exact hurwitz_div_rem_right hurwitz_div_rem_left
    octonion_div_rem_right octonion_div_rem_left);

sub ints { return [ map { 0 + $_ } split /;/xms, $_[0] ] }
sub flat { return join q{;}, @{ $_[0] } }
sub text { return $_[0] ? 'True' : 'False' }
sub rats { return [ map { $_ } split /;/xms, $_[0] ] }

# Given the generated rows, when each function runs, then its text equals the fixture result,
# error rows included.
my %seen;
for my $r ( @{ read_table('integral.tsv') } ) {
    my ( $f, $args, $want ) = @{$r}{qw(fn args result)};
    my ( $order, @p ) = split /[|]/xms, $args;
    $seen{$f}++;
    my @got = eval {
        if    ( $f eq 'is_hurwitz' )           { text( is_hurwitz( ints( $p[0] ) ) ) }
        elsif ( $f eq 'is_integral_octonion' ) { text( is_integral_octonion( $order, ints( $p[0] ) ) ) }
        elsif ( $f eq 'hurwitz_mul' )          { flat( hurwitz_mul( ints( $p[0] ), ints( $p[1] ) ) ) }
        elsif ( $f eq 'hurwitz_norm' )         { hurwitz_norm( ints( $p[0] ) ) }
        elsif ( $f eq 'integral_octonion_mul' ) {
            flat( integral_octonion_mul( $order, ints( $p[0] ), ints( $p[1] ) ) );
        }
        elsif ( $f eq 'octonion_norm' )   { octonion_norm( $order, ints( $p[0] ) ) }
        elsif ( $f eq 'hurwitz_count' )   { hurwitz_count( $p[0] ) }
        elsif ( $f eq 'octonion_count' )  { octonion_count( $p[0] ) }
        elsif ( $f eq 'hurwitz_unit' )    { flat( hurwitz_unit( $p[0] ) ) }
        elsif ( $f eq 'octonion_unit' )   { flat( octonion_unit( $order, $p[0] ) ) }
        elsif ( $f eq 'hurwitz_nearest' ) {
            my $x = hurwitz_nearest( [ map { eval_rat($_) } @{ rats( $p[0] ) } ] );
            my $e = hurwitz_nearest_exact( rats( $p[0] ) );
            flat($x) eq flat($e) ? flat($x) : 'exact route differs';
        }
        elsif ( $f eq 'octonion_nearest' ) {
            my $x = octonion_nearest( $order, [ map { eval_rat($_) } @{ rats( $p[0] ) } ] );
            my $e = octonion_nearest_exact( $order, rats( $p[0] ) );
            flat($x) eq flat($e) ? flat($x) : 'exact route differs';
        }
        elsif ( $f eq 'hurwitz_div_rem_right' ) {
            my ( $q, $s ) = hurwitz_div_rem_right( ints( $p[0] ), ints( $p[1] ) );
            flat($q) . q{|} . flat($s);
        }
        elsif ( $f eq 'hurwitz_div_rem_left' ) {
            my ( $q, $s ) = hurwitz_div_rem_left( ints( $p[0] ), ints( $p[1] ) );
            flat($q) . q{|} . flat($s);
        }
        elsif ( $f eq 'octonion_div_rem_right' ) {
            my ( $q, $s ) = octonion_div_rem_right( $order, ints( $p[0] ), ints( $p[1] ) );
            flat($q) . q{|} . flat($s);
        }
        elsif ( $f eq 'octonion_div_rem_left' ) {
            my ( $q, $s ) = octonion_div_rem_left( $order, ints( $p[0] ), ints( $p[1] ) );
            flat($q) . q{|} . flat($s);
        }
        else { "unknown function $f" }
    };
    my $got = @got ? $got[0] : ( ref $@ && $@->kind eq 'InvalidInput' ? 'InvalidInput:' . $@->name : 'NoValue' );
    is( $got, $want, "$f $r->{case}" );
}
is( scalar keys %seen, 16, 'every integral function has a replay' );

sub eval_rat {
    my ($t) = @_;
    my ( $n, $d ) = split m{/}xms, $t;
    return defined $d ? $n / $d : 0 + $n;
}

# Given 2**62 in a norm, when it is computed, then it throws NoValue.
my $big = 2**62;
ok( !eval { hurwitz_norm( [ $big, $big, $big, $big ] ); 1 }, 'norm overflow throws' );
is( $@->kind, 'NoValue', 'overflow is NoValue' );

# Given order 3 and norm 2, when each element is visited, then there are 2160 of them.
my $count = 0;
octonion_for_each( 3, 2, sub { $count++ } );
is( $count, 2160, 'octonion_for_each count' );
is( octonion_count(2), 2160, 'octonion_count' );
ok( !eval { octonion_for_each( 0, 2, sub { } ); 1 }, 'a bad order throws' );

# Given the division example of the page, then q and r are as shown.
my ( $q, $r ) = octonion_div_rem_right( 1, [ 14, 2, 0, 0, 0, 0, 0, 0 ], [ 4, 2, 0, 0, 0, 2, 0, 0 ] );
is( [ flat($q), flat($r) ], [ '6;-2;0;0;0;-2;0;0', '-2;0;0;0;0;-2;0;0' ], 'page example' );

done_testing;
