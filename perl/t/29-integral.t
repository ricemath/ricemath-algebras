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
use Fixture                            qw(read_table);
use Math::RiceMath::Algebras::Integral qw(is_hurwitz is_integral_octonion hurwitz_mul
    hurwitz_norm integral_octonion_mul octonion_norm hurwitz_count octonion_count hurwitz_for_each
    octonion_for_each hurwitz_unit octonion_unit hurwitz_nearest hurwitz_nearest_exact
    octonion_nearest octonion_nearest_exact hurwitz_div_rem_right hurwitz_div_rem_left
    octonion_div_rem_right octonion_div_rem_left);

sub ints {
    my ($t) = @_;
    return [ map { 0 + $_ } split /;/xms, $t ];
}
sub flat { my ($v) = @_; return join q{;}, @{$v} }
sub text { my ($t) = @_; return $t ? 'True' : 'False' }
sub rats { my ($t) = @_; return [ split /;/xms, $t ] }
sub pair { my ( $q, $s ) = @_; return flat($q) . q{|} . flat($s) }

sub eval_rat {
    my ($t) = @_;
    my ( $n, $d ) = split m{/}xms, $t;
    return defined $d ? $n / $d : 0 + $n;
}

sub nearest_pair {
    my ( $float, $exact, $order, $p ) = @_;
    my @lead = defined $order ? ($order) : ();
    my $x    = $float->( @lead, [ map { eval_rat($_) } @{ rats($p) } ] );
    my $e    = $exact->( @lead, rats($p) );
    return flat($x) eq flat($e) ? flat($x) : 'exact route differs';
}

# Each entry takes ( $order, @p ) and returns the result text.
my %call = (
    is_hurwitz           => sub { my ( $o, @p ) = @_; return text( is_hurwitz( ints( $p[0] ) ) ) },
    is_integral_octonion =>
        sub { my ( $o, @p ) = @_; return text( is_integral_octonion( $o, ints( $p[0] ) ) ) },
    hurwitz_mul =>
        sub { my ( $o, @p ) = @_; return flat( hurwitz_mul( ints( $p[0] ), ints( $p[1] ) ) ) },
    hurwitz_norm          => sub { my ( $o, @p ) = @_; return hurwitz_norm( ints( $p[0] ) ) },
    integral_octonion_mul => sub {
        my ( $o, @p ) = @_;
        return flat( integral_octonion_mul( $o, ints( $p[0] ), ints( $p[1] ) ) );
    },
    octonion_norm   => sub { my ( $o, @p ) = @_; return octonion_norm( $o, ints( $p[0] ) ) },
    hurwitz_count   => sub { my ( $o, @p ) = @_; return hurwitz_count( $p[0] ) },
    octonion_count  => sub { my ( $o, @p ) = @_; return octonion_count( $p[0] ) },
    hurwitz_unit    => sub { my ( $o, @p ) = @_; return flat( hurwitz_unit( $p[0] ) ) },
    octonion_unit   => sub { my ( $o, @p ) = @_; return flat( octonion_unit( $o, $p[0] ) ) },
    hurwitz_nearest => sub {
        my ( $o, @p ) = @_;
        return nearest_pair( \&hurwitz_nearest, \&hurwitz_nearest_exact, undef, $p[0] );
    },
    octonion_nearest => sub {
        my ( $o, @p ) = @_;
        return nearest_pair( \&octonion_nearest, \&octonion_nearest_exact, $o, $p[0] );
    },
    hurwitz_div_rem_right => sub {
        my ( $o, @p ) = @_;
        return pair( hurwitz_div_rem_right( ints( $p[0] ), ints( $p[1] ) ) );
    },
    hurwitz_div_rem_left => sub {
        my ( $o, @p ) = @_;
        return pair( hurwitz_div_rem_left( ints( $p[0] ), ints( $p[1] ) ) );
    },
    octonion_div_rem_right => sub {
        my ( $o, @p ) = @_;
        return pair( octonion_div_rem_right( $o, ints( $p[0] ), ints( $p[1] ) ) );
    },
    octonion_div_rem_left => sub {
        my ( $o, @p ) = @_;
        return pair( octonion_div_rem_left( $o, ints( $p[0] ), ints( $p[1] ) ) );
    },
);

# Given the generated rows, when each function runs, then its text equals the fixture result,
# error rows included.
my %seen;
for my $r ( @{ read_table('integral.tsv') } ) {
    my ( $f, $args, $want ) = @{$r}{qw(fn args result)};
    my ( $order, @p ) = split /[|]/xms, $args;
    $seen{$f}++;
    my $run = $call{$f} || sub {"unknown function $f"};
    my @got = eval { $run->( $order, @p ) };
    my $got
        = @got
        ? $got[0]
        : ( ref $@ && $@->kind eq 'InvalidInput' ? 'InvalidInput:' . $@->name : 'NoValue' );
    is( $got, $want, "$f $r->{case}" );
}
is( scalar keys %seen, 16, 'every integral function has a replay' );

# Given 2**62 in a norm, when it is computed, then it throws NoValue.
my $big = 2**62;
ok( !eval { hurwitz_norm( [ $big, $big, $big, $big ] ); 1 }, 'norm overflow throws' );
is( $@->kind, 'NoValue', 'overflow is NoValue' );

# Given order 3 and norm 2, when each element is visited, then there are 2160 of them.
my $count = 0;
octonion_for_each( 3, 2, sub { $count++ } );
is( $count,            2160, 'octonion_for_each count' );
is( octonion_count(2), 2160, 'octonion_count' );
ok( !eval {
        octonion_for_each( 0, 2, sub { } );
        1;
    },
    'a bad order throws'
);

# Given the division example of the page, then q and r are as shown.
my ( $q, $r )
    = octonion_div_rem_right( 1, [ 14, 2, 0, 0, 0, 0, 0, 0 ], [ 4, 2, 0, 0, 0, 2, 0, 0 ] );
is( [ flat($q), flat($r) ], [ '6;-2;0;0;0;-2;0;0', '-2;0;0;0;0;-2;0;0' ], 'page example' );

done_testing;

1;
