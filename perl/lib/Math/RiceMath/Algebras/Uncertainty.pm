package Math::RiceMath::Algebras::Uncertainty;
use 5.020;
## no critic (BuiltinFunctions::ProhibitComplexMappings) -- Per-component maps stay inline.
## no critic (NamingConventions::ProhibitAmbiguousNames) -- left and right name operands as in Rust.
## no critic (Subroutines::ProhibitManyArgs) -- Retains the Rust argument order.
use strict;
use warnings;
use Exporter                             qw(import);
use Math::RiceMath::Algebras::Error      qw(invalid);
use Math::RiceMath::Algebras::Scalar     qw(scalar_type);
use Math::RiceMath::Algebras::Cd         ();
use Math::RiceMath::Algebras::Division   ();
use Math::RiceMath::Algebras::ExpLog     ();
use Math::RiceMath::Algebras::Matrix     qw(left_mul_matrix right_mul_matrix);
use Math::RiceMath::Algebras::Expression ();
our $VERSION   = 'v0.1.2';
our @EXPORT_OK = qw(mul_u norm_u inverse_u div_right_u div_left_u exp_u ln_u std_devs evaluate_u);

# The method is first-order propagation of uncertainty, C_out = J C J^T (same as the Rust module).
# An uncertainty is { std_dev => [n numbers] } or { covariance => [n * n numbers] }.

sub _finite { my ($v) = @_; return defined $v && !ref $v && $v == $v && abs($v) < 9**9**9 }

sub _cov {
    my ( $n, $u ) = @_;
    invalid( 'std_dev', 'an uncertainty is { std_dev => [...] } or { covariance => [...] }' )
        ->throw
        if ref $u ne 'HASH' || 1 != grep { exists $u->{$_} } qw(std_dev covariance);
    my @c = (0) x ( $n * $n );
    if ( exists $u->{std_dev} ) {
        my $s = $u->{std_dev};
        invalid( 'std_dev', 'one value for each component' )->throw
            if ref $s ne 'ARRAY' || @{$s} != $n;
        for my $i ( 0 .. $n - 1 ) {
            invalid( 'std_dev', 'must be finite and not negative' )->throw
                if !_finite( $s->[$i] ) || $s->[$i] < 0;
            $c[ $i * $n + $i ] = $s->[$i] * $s->[$i];
        }
        return \@c;
    }
    my $m = $u->{covariance};
    invalid( 'std_dev', 'a covariance matrix has dim * dim values' )->throw
        if ref $m ne 'ARRAY' || @{$m} != $n * $n;
    invalid( 'std_dev', 'must be finite and not negative' )->throw if grep { !_finite($_) } @{$m};
    for my $i ( 0 .. $n - 1 ) {
        invalid( 'std_dev', 'must be finite and not negative' )->throw if $m->[ $i * $n + $i ] < 0;
        for my $j ( 0 .. $i - 1 ) {
            my ( $ij, $ji ) = ( $m->[ $i * $n + $j ], $m->[ $j * $n + $i ] );
            invalid( 'std_dev', 'the covariance must be symmetric and positive' )->throw
                if abs( $ij - $ji ) > 1e-9 * ( abs($ij) + abs($ji) )
                || $ij * $ij > $m->[ $i * $n + $i ] * $m->[ $j * $n + $j ] * ( 1 + 1e-9 );
        }
    }
    return [ @{$m} ];
}

# a (r x n) * b (n x m), row-major.
sub _gemm {
    my ( $a, $r, $n, $b, $m ) = @_;
    my @o = (0) x ( $r * $m );
    for my $i ( 0 .. $r - 1 ) {
        for my $k ( 0 .. $n - 1 ) {
            my $x = $a->[ $i * $n + $k ];
            next if $x == 0;
            $o[ $i * $m + $_ ] += $x * $b->[ $k * $m + $_ ] for 0 .. $m - 1;
        }
    }
    return \@o;
}

sub _transpose {
    my ( $a, $r, $c ) = @_;
    return [
        map {
            my $j = $_;
            map { $a->[ $_ * $c + $j ] } 0 .. $r - 1
        } 0 .. $c - 1
    ];
}

# J (r x c) C (c x c) J^T, added to $acc (r x r) when given.
sub _sandwich {
    my ( $j, $r, $c, $cin, $acc ) = @_;
    my $t = _gemm( $j, $r, $c, $cin,                     $c );
    my $o = _gemm( $t, $r, $c, _transpose( $j, $r, $c ), $r );
    return $o if !$acc;
    $acc->[$_] += $o->[$_] for 0 .. $#{$o};
    return $acc;
}

sub _load {
    my ( $sig, $name, $a, $u, $type ) = @_;
    Math::RiceMath::Algebras::Cd::_element( $sig, $name, $a, $type );    ## no critic (Subroutines::ProtectPrivateSubs) -- Reuse checked validation.
    return _cov( $sig->dim, $u );
}

sub _mat {
    my ( $left, $sig, $a ) = @_;
    my @m = (0) x ( $sig->dim**2 );
    ( $left ? \&left_mul_matrix : \&right_mul_matrix )->( $sig, $a, \@m );
    return \@m;
}

sub _out { my ( $sig, $out ) = @_; $out->[$_] //= 0 for 0 .. $sig->dim - 1; return }

sub mul_u {
    my ( $sig, $a, $ua, $b, $ub, $out ) = @_;
    my $type = scalar_type('f64');
    my $n    = $sig->dim;
    my $ca   = _load( $sig, 'a', $a, $ua, $type );
    my $cb   = _load( $sig, 'b', $b, $ub, $type );
    _out( $sig, $out );
    Math::RiceMath::Algebras::Cd::mul( $sig, $a, $b, $out, $type );
    my $c = _sandwich( _mat( 0, $sig, $b ), $n, $n, $ca );
    return _sandwich( _mat( 1, $sig, $a ), $n, $n, $cb, $c );
}

sub norm_u {
    my ( $sig, $a, $ua ) = @_;
    my $type = scalar_type('f64');
    my $n    = $sig->dim;
    my $ca   = _load( $sig, 'a', $a, $ua, $type );
    my $v    = Math::RiceMath::Algebras::Cd::norm( $sig, $a, $type );
    my @g    = map { 2 * $sig->weight($_) * $a->[$_] } 0 .. $n - 1;
    my $c    = _sandwich( \@g, 1, $n, $ca );
    return ( $v, $c->[0] );
}

sub _inverse_jacobian {
    my ( $sig, $a ) = @_;
    my $n   = $sig->dim;
    my @inv = (0) x $n;
    Math::RiceMath::Algebras::Division::inverse( $sig, $a, \@inv );
    my $j = _gemm( _mat( 0, $sig, \@inv ), $n, $n, _mat( 1, $sig, \@inv ), $n );
    return ( [ map { -$_ } @{$j} ], \@inv );
}

sub inverse_u {
    my ( $sig, $a, $ua, $out ) = @_;
    my $type = scalar_type('f64');
    my $n    = $sig->dim;
    my $ca   = _load( $sig, 'a', $a, $ua, $type );
    _out( $sig, $out );
    Math::RiceMath::Algebras::Division::inverse( $sig, $a, $out, $type );
    my ($j) = _inverse_jacobian( $sig, $a );
    return _sandwich( $j, $n, $n, $ca );
}

sub _quotient {
    my ( $right, $sig, $a, $ua, $b, $ub, $out ) = @_;
    my $type = scalar_type('f64');
    my $n    = $sig->dim;
    my $ca   = _load( $sig, 'a', $a, $ua, $type );
    my $cb   = _load( $sig, 'b', $b, $ub, $type );
    _out( $sig, $out );
    my $divide
        = $right
        ? \&Math::RiceMath::Algebras::Division::div_right
        : \&Math::RiceMath::Algebras::Division::div_left;
    $divide->( $sig, $a, $b, $out, $type );

  # right: a inv(b): d/da = R_inv, d/db = L_a J_inv. left: inv(b) a: d/da = L_inv, d/db = R_a J_inv.
    my ( $ji, $inv ) = _inverse_jacobian( $sig, $b );
    my $c  = _sandwich( _mat( $right ? 0 : 1, $sig, $inv ), $n, $n, $ca );
    my $jb = _gemm( _mat( $right     ? 1 : 0, $sig, $a ), $n, $n, $ji, $n );
    return _sandwich( $jb, $n, $n, $cb, $c );
}

sub div_right_u { my (@args) = @_; return _quotient( 1, @args ) }
sub div_left_u  { my (@args) = @_; return _quotient( 0, @args ) }

# The Jacobian of f at a by central differences in double precision.
sub _numeric_jacobian {
    my ( $sig, $f, $a ) = @_;
    my $n     = $sig->dim;
    my $scale = 1;
    for my $v ( @{$a} ) { $scale = abs $v if abs $v > $scale }
    my $h = 6.0e-6 * $scale;
    my @j = (0) x ( $n * $n );
    for my $k ( 0 .. $n - 1 ) {
        my @ap = @{$a};
        my @am = @{$a};
        $ap[$k] += $h;
        $am[$k] -= $h;
        my @fp = (0) x $n;
        my @fm = (0) x $n;
        $f->( $sig, \@ap, \@fp );
        $f->( $sig, \@am, \@fm );
        $j[ $_ * $n + $k ] = ( $fp[$_] - $fm[$_] ) / ( 2 * $h ) for 0 .. $n - 1;
    }
    return \@j;
}

sub _elementary {
    my ( $f, $sig, $a, $ua, $out ) = @_;
    my $type = scalar_type('f64');
    my $ca   = _load( $sig, 'a', $a, $ua, $type );
    _out( $sig, $out );
    $f->( $sig, $a, $out, $type );
    my $j = _numeric_jacobian( $sig, $f, $a );
    return _sandwich( $j, $sig->dim, $sig->dim, $ca );
}

sub exp_u { my (@args) = @_; return _elementary( \&Math::RiceMath::Algebras::ExpLog::exp, @args ) }
sub ln_u  { my (@args) = @_; return _elementary( \&Math::RiceMath::Algebras::ExpLog::ln,  @args ) }

# One stack entry of evaluate_u: the value and its Jacobian (n x width, row-major) with respect to
# all components of all inputs, so an input used twice is one variable.
sub _step_u {
    my ( $sig, $op, $st, $n, $w ) = @_;
    if ( $op eq 'neg' || $op eq 'conj' || $op eq 'inv' ) {
        my $e = pop @{$st};
        my ( $v, $j ) = ( $e->{v}, $e->{j} );
        if ( $op eq 'neg' ) {
            push @{$st}, { v => [ map { -$_ } @{$v} ], j => [ map { -$_ } @{$j} ] };
        }
        elsif ( $op eq 'conj' ) {
            push @{$st},
                {
                v => [ map { $_             ? -$v->[$_] : $v->[$_] } 0 .. $n - 1 ],
                j => [ map { int( $_ / $w ) ? -$j->[$_] : $j->[$_] } 0 .. $#{$j} ],
                };
        }
        else {
            my ( $ji, $inv ) = _inverse_jacobian( $sig, $v );
            push @{$st}, { v => $inv, j => _gemm( $ji, $n, $n, $j, $w ) };
        }
        return;
    }
    my $b = pop @{$st};
    my $a = pop @{$st};
    if ( $op eq 'add' || $op eq 'sub' ) {
        my $s = $op eq 'add' ? 1 : -1;
        push @{$st},
            {
            v => [ map { $a->{v}[$_] + $s * $b->{v}[$_] } 0 .. $n - 1 ],
            j => [ map { $a->{j}[$_] + $s * $b->{j}[$_] } 0 .. $#{ $a->{j} } ],
            };
        return;
    }
    my @v = (0) x $n;
    Math::RiceMath::Algebras::Cd::mul( $sig, $a->{v}, $b->{v}, \@v, scalar_type('f64') );
    my $ja = _gemm( _mat( 0, $sig, $b->{v} ), $n, $n, $a->{j}, $w );
    my $jb = _gemm( _mat( 1, $sig, $a->{v} ), $n, $n, $b->{j}, $w );
    push @{$st}, { v => \@v, j => [ map { $ja->[$_] + $jb->[$_] } 0 .. $#{$ja} ] };
    return;
}

sub evaluate_u {
    my ( $sig, $steps, $inputs, $uncs, $out ) = @_;
    my $type = scalar_type('f64');
    my $n    = $sig->dim;
    invalid( 'inputs', 'must be an array of elements' )->throw if ref $inputs ne 'ARRAY';
    Math::RiceMath::Algebras::Expression::expression_check( $steps, scalar @{$inputs} );
    invalid( 'std_dev', 'one uncertainty for each input' )->throw
        if ref $uncs ne 'ARRAY' || @{$uncs} != @{$inputs};
    my $k  = @{$inputs};
    my $w  = $k * $n;
    my @ci = map { _load( $sig, 'inputs', $inputs->[$_], $uncs->[$_], $type ) } 0 .. $k - 1;
    _out( $sig, $out );
    Math::RiceMath::Algebras::Expression::expression_evaluate( $sig, $steps, $inputs, $out, $type );
    my @st;

    for my $s ( @{$steps} ) {
        if ( $s =~ /\Ax([0-9]+)\z/xms ) {
            my $i = $1;
            my @j = (0) x ( $n * $w );
            $j[ $_ * $w + $i * $n + $_ ] = 1 for 0 .. $n - 1;
            push @st, { v => [ @{ $inputs->[$i] } ], j => \@j };
            next;
        }
        _step_u( $sig, $s, \@st, $n, $w );
    }
    my $jr = $st[0]{j};
    my $c;
    for my $i ( 0 .. $k - 1 ) {
        my @jm = map { my $r = $_; @{$jr}[ $r * $w + $i * $n .. $r * $w + $i * $n + $n - 1 ] }
            0 .. $n - 1;
        $c = _sandwich( \@jm, $n, $n, $ci[$i], $c );
    }
    return $c;
}

sub std_devs {
    my ( $cov, $n ) = @_;
    invalid( 'cov', 'must hold n * n values' )->throw if ref $cov ne 'ARRAY' || @{$cov} < $n * $n;
    return [ map { my $v = $cov->[ $_ * $n + $_ ]; $v > 0 ? sqrt $v : 0 } 0 .. $n - 1 ];
}

1;

__END__

=head1 NAME

Math::RiceMath::Algebras::Uncertainty - Standard uncertainties of algebra results in pure Perl

=head1 SYNOPSIS

    use Math::RiceMath::Algebras qw(Signature mul_u std_devs);
    my @out = (0) x 4;
    my $cov = mul_u( Signature()->QUATERNION, [ 1, 0, 0, 0 ], { std_dev => [ 0.1, 0, 0, 0 ] },
        [ 0, 1, 0, 0 ], { std_dev => [ 0, 0, 0, 0 ] }, \@out );
    print join( ' ', @{ std_devs( $cov, 4 ) } ), "\n";

=head1 DESCRIPTION

Each C<_u> function gives the value of the plain function and the covariance matrix (C<n * n>, row-major, a list ref) of the result. First derivative, one sigma; not a guaranteed bound. The uncertainty of an input is C<< { std_dev => [...] } >> (one value for each component) or C<< { covariance => [...] } >>. Different inputs are independent. C<evaluate_u> and C<rotate_u> are not in Perl yet.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>.

=head1 LICENSE

Copyright Kevin J. Rice. Licensed under MIT OR Apache-2.0, at your option.

=cut
