package Math::RiceMath::Algebras::Expression;
use 5.020;
## no critic (Subroutines::ProtectPrivateSubs) -- Reuse the port's checked input validation.
use strict;
use warnings;
use Exporter                           qw(import);
use Math::BigInt                       ();
use Math::RiceMath::Algebras::Error    qw(invalid fit);
use Math::RiceMath::Algebras::Scalar   qw(scalar_type);
use Math::RiceMath::Algebras::Cd       ();
use Math::RiceMath::Algebras::Division ();
use Math::RiceMath::Algebras::Exact    ();
our $VERSION   = 'v0.1.2';
our @EXPORT_OK = qw(expression_check expression_evaluate expression_parse expression_write
    left_bracketing right_bracketing balanced_bracketing bracketing_count next_bracketing bracketing_length);

# A step is 'x<k>' (push input k), 'mul', 'add', 'sub' (pop b, pop a, push a op b), or
# 'neg', 'conj', 'inv' (replace the top).
my %ARITY = ( mul => 2, add => 2, sub => 2, neg => 1, conj => 1, inv => 1 );

sub _bad { my ( $pos, $reason ) = @_; return invalid( 'steps', "$reason at $pos" )->throw }

sub _arity {
    my ($s) = @_;
    return 0          if defined $s && !ref $s && $s =~ /\Ax[0-9]+\z/xms;
    return $ARITY{$s} if defined $s && !ref $s && exists $ARITY{$s};
    return;
}

sub expression_check {
    my ( $steps, $count ) = @_;
    invalid( 'steps', 'must be an array reference' )->throw if ref $steps ne 'ARRAY';
    my ( $depth, $max ) = ( 0, 0 );
    for my $i ( 0 .. $#{$steps} ) {
        my $s = $steps->[$i];
        my $a = _arity($s);
        _bad( $i, 'unknown step' ) if !defined $a;
        _bad( $i, 'input number out of range' )
            if $a == 0 && defined $count && substr( $s, 1 ) >= $count;
        _bad( $i, 'too few elements on the stack' ) if $depth < $a;
        $depth = $depth - $a + 1;
        $max   = $depth if $depth > $max;
    }
    _bad( scalar @{$steps}, 'the expression must leave exactly one element' ) if $depth != 1;
    return $max;
}

sub _ops {
    my ( $sig, $type ) = @_;
    if ($type) {
        return (
            mul => sub {
                my @o = ( $type->zero ) x $sig->dim;
                Math::RiceMath::Algebras::Cd::mul( $sig, $_[0], $_[1], \@o, $type );
                \@o;
            },
            add => sub {
                my ( $a, $b ) = @_;
                [ map { fit( $type->checked_add( $a->[$_], $b->[$_] ) ) } 0 .. $#{$a} ];
            },
            sub => sub {
                my ( $a, $b ) = @_;
                [ map { fit( $type->checked_sub( $a->[$_], $b->[$_] ) ) } 0 .. $#{$a} ];
            },
            neg => sub {
                my ($a) = @_;
                [ map { fit( $type->checked_neg($_) ) } @{$a} ];
            },
            conj => sub {
                my @o = ( $type->zero ) x $sig->dim;
                Math::RiceMath::Algebras::Cd::conj( $sig, $_[0], \@o, $type );
                \@o;
            },
            inv => sub {
                my @o = ( $type->zero ) x $sig->dim;
                Math::RiceMath::Algebras::Division::inverse( $sig, $_[0], \@o, $type );
                \@o;
            },
        );
    }
    my $z = sub { my @o = (undef) x $sig->dim; \@o };
    return (
        mul => sub {
            my $o = $z->();
            Math::RiceMath::Algebras::Exact::mul_exact( $sig, $_[0], $_[1], $o );
            $o;
        },
        add => sub {
            my ( $a, $b ) = @_;
            [ map { $a->[$_] + $b->[$_] } 0 .. $#{$a} ];
        },
        sub => sub {
            my ( $a, $b ) = @_;
            [ map { $a->[$_] - $b->[$_] } 0 .. $#{$a} ];
        },
        neg => sub {
            [ map { -$_ } @{ $_[0] } ]
        },
        conj => sub {
            my $o = $z->();
            Math::RiceMath::Algebras::Exact::conj_exact( $sig, $_[0], $o );
            $o;
        },
        inv => sub {
            my $o = $z->();
            Math::RiceMath::Algebras::Exact::inverse_exact( $sig, $_[0], $o );
            $o;
        },
    );
}

# Inputs of Math::BigRat or surd objects are exact; otherwise the numbers have the type $type
# (default f64).
sub expression_evaluate {
    my ( $sig, $steps, $inputs, $out, $type ) = @_;
    invalid( 'inputs', 'must be an array of elements' )->throw if ref $inputs ne 'ARRAY';
    expression_check( $steps, scalar @{$inputs} );
    my $exact
        = @{$inputs} && ref $inputs->[0] eq 'ARRAY' && @{ $inputs->[0] } && ref $inputs->[0][0];
    $type = $exact ? undef : ( $type // scalar_type('f64') );
    for my $x ( @{$inputs} ) {
        if ($type) { Math::RiceMath::Algebras::Cd::_element( $sig, 'inputs', $x, $type ) }
        else       { Math::RiceMath::Algebras::Exact::_check( $sig, 'inputs', $x ) }
    }
    Math::RiceMath::Algebras::Cd::_out( $sig, $out );
    my %op = _ops( $sig, $type );
    my @st;
    for my $s ( @{$steps} ) {
        if ( $s =~ /\Ax([0-9]+)\z/xms ) { push @st, [ @{ $inputs->[$1] } ]; next }
        if ( $ARITY{$s} == 2 ) { my $b = pop @st; my $a = pop @st; push @st, $op{$s}->( $a, $b ) }
        else                   { push @st, $op{$s}->( pop @st ) }
    }
    @{$out}[ 0 .. $sig->dim - 1 ] = @{ $st[0] };
    return;
}

sub left_bracketing {
    my ($n) = @_;
    _count($n);
    return [ 'x0', map { ( 'x' . $_, 'mul' ) } 1 .. $n - 1 ];
}

sub right_bracketing {
    my ($n) = @_;
    _count($n);
    return [ ( map {"x$_"} 0 .. $n - 1 ), ('mul') x ( $n - 1 ) ];
}

sub _balanced {
    my ( $first, $n ) = @_;
    return ["x$first"] if $n == 1;
    my $half = int( $n / 2 );
    return [ @{ _balanced( $first, $half ) }, @{ _balanced( $first + $half, $n - $half ) }, 'mul' ];
}
sub balanced_bracketing { my ($n) = @_; _count($n); return _balanced( 0, $n ) }

sub _count {
    my ($n) = @_;
    invalid( 'n', 'must be a whole number from 1 to 64' )->throw
        if !defined $n || $n !~ /\A[0-9]+\z/xms || $n < 1 || $n > 64;
    return;
}

# The unsigned 64-bit word size, checked before doubling the factor count.
sub bracketing_length {
    my ($n) = @_;
    invalid( 'n', 'must be a positive integer' )->throw
        if !defined $n || $n !~ /\A[0-9]+\z/xms || $n < 1;
    my $length = Math::BigInt->new("$n") * 2 - 1;
    fit(undef) if $length >= Math::BigInt->new('18446744073709551615');
    return $length->bstr;
}

# The Catalan number C(n-1), or undef when it does not fit in 64 bits.
sub bracketing_count {
    my ($n) = @_;
    return if !defined $n || $n !~ /\A[0-9]+\z/xms || $n < 1;
    my $c = Math::BigInt->bone;
    for my $i ( 0 .. $n - 2 ) { $c = $c * ( 2 * ( 2 * $i + 1 ) ) / ( $i + 2 ) }
    return if $c > Math::BigInt->new('18446744073709551615');
    return $c->bstr;
}

# Steps the word to the next bracketing (lexicographic, input before mul); returns 1 or 0.
sub next_bracketing {
    my ($word) = @_;
    my ( $height, $best ) = ( 0, undef );
    for my $p ( 0 .. $#{$word} ) {
        my $s = $word->[$p];
        if ( $s =~ /\Ax[0-9]+\z/xms ) {
            if ( $height >= 2 ) {
                my $h     = $height - 1;
                my $r     = @{$word} - $p - 1;
                my $two_a = $r + 1 - $h;
                $best = [ $p, $two_a / 2 ] if $two_a >= 0 && $two_a % 2 == 0 && $two_a / 2 <= $r;
            }
            $height++;
        }
        elsif ( $s eq 'mul' ) {
            _bad( $p, 'not a bracketing' ) if $height < 2;
            $height--;
        }
        else { _bad( $p, 'not a bracketing: only input and mul steps' ) }
    }
    _bad( scalar @{$word}, 'not a bracketing' ) if $height != 1;
    return 0                                    if !$best;
    my ( $p, $leaves ) = @{$best};
    for my $i ( $p .. $#{$word} ) {
        $word->[$i] = ( $i == $p || $i > $p + $leaves ) ? 'mul' : 'x0';
    }
    my $k = 0;
    for my $s ( @{$word} ) { $s = 'x' . $k++ if $s =~ /\Ax/xms }
    return 1;
}

sub _start {
    my ( $steps, $end ) = @_;
    my ( $need,  $i )   = ( 1, $end );
    while (1) {
        $need = $need - 1 + _arity( $steps->[$i] );
        return $i if $need == 0;
        $i--;
        _bad( $i, 'bad shape' ) if $i < 0;
    }
    return;
}

sub _operand {
    my ( $steps, $end ) = @_;
    my $text = _node( $steps, $end );
    return _arity( $steps->[$end] ) == 2 ? "($text)" : $text;
}

my %SYMBOL = ( mul => '*', add => '+', sub => '-' );

sub _node {
    my ( $steps, $end ) = @_;
    my $s = $steps->[$end];
    return $s                                      if _arity($s) == 0;
    return '-' . _operand( $steps, $end - 1 )      if $s eq 'neg';
    return "$s(" . _node( $steps, $end - 1 ) . ')' if $s eq 'conj' || $s eq 'inv';
    my $right_end   = $end - 1;
    my $right_start = _start( $steps, $right_end );
    return _operand( $steps, $right_start - 1 ) . $SYMBOL{$s} . _operand( $steps, $right_end );
}

sub expression_write {
    my ($steps) = @_;
    expression_check($steps);
    return _node( $steps, $#{$steps} );
}

sub expression_parse {
    my ($text) = @_;
    invalid( 'text', 'must be a string' )->throw if !defined $text || ref $text;
    my ( $pos, @out ) = (0);
    my ( $expr, $term, $factor );
    my $eat = sub { substr( $text, $pos, 1 ) eq $_[0] ? ( $pos++, 1 )[1] : 0 };
    $factor = sub {
        my ($depth) = @_;
        _bad( $pos, 'brackets nested too deep' ) if $depth >= 64;
        if ( $eat->('-') ) { $factor->( $depth + 1 ); push @out, 'neg'; return }
        if ( $eat->('(') ) {
            $expr->( $depth + 1 );
            _bad( $pos, 'expected a closing bracket' ) if !$eat->(')');
            return;
        }
        for my $w (qw(conj inv)) {
            if ( substr( $text, $pos, length($w) + 1 ) eq "$w(" ) {
                $pos += length($w) + 1;
                $expr->( $depth + 1 );
                _bad( $pos, 'expected a closing bracket' ) if !$eat->(')');
                push @out, $w;
                return;
            }
        }
        if ( $eat->('x') ) {
            my $start = $pos;
            $pos++ while substr( $text, $pos, 1 ) =~ /\A[0-9]\z/xms;
            _bad( $start, 'expected digits after x' ) if $pos == $start;
            push @out, 'x' . substr( $text, $start, $pos - $start );
            return;
        }
        _bad( $pos, 'expected x<number>, a bracket, -, conj( or inv(' );
    };
    $term = sub {
        my ($depth) = @_;
        $factor->($depth);
        if ( $eat->('*') ) {
            $factor->($depth);
            push @out, 'mul';
            _bad( $pos, 'a product of three factors needs brackets' )
                if substr( $text, $pos, 1 ) eq '*';
        }
        return;
    };
    $expr = sub {
        my ($depth) = @_;
        $term->($depth);
        while ( substr( $text, $pos, 1 ) =~ /\A[+-]\z/xms ) {
            my $step = $eat->('+') ? 'add' : do { $pos++; 'sub' };
            $term->($depth);
            push @out, $step;
        }
        return;
    };
    $expr->(0);
    _bad( $pos, 'unexpected text after the expression' ) if $pos != length $text;
    return \@out;
}
1;
__END__

=head1 NAME

Math::RiceMath::Algebras::Expression - expressions that keep their brackets

=head1 SYNOPSIS

    use Math::RiceMath::Algebras::Expression qw(expression_parse expression_write);
    print expression_write( expression_parse('(x0*x1)*x2') ), "\n";

=head1 DESCRIPTION

From the octonions on, C<(ab)c> and C<a(bc)> differ, so an expression is a list of steps in postfix order. A step is C<x0>, C<x1> ... (push that input), C<mul>, C<add>, C<sub> (pop b, pop a, push the result) or C<neg>, C<conj>, C<inv> (replace the top). C<expression_check(\@steps[,$inputs])> returns the stack depth. C<expression_evaluate($sig,\@steps,\@inputs,\@out[,$type])> evaluates it; inputs of C<Math::BigRat> or C<surd> objects give exact results, other inputs use the scalar type (default f64). C<expression_parse($text)> reads C<x0>, C<(a*b)>, C<a+b>, C<a-b>, C<-a>, C<conj(a)> and C<inv(a)>; C<*> binds tighter than C<+> and C<->, and C<x0*x1*x2> is an error that asks for brackets. C<expression_write(\@steps)> brackets each operand that is a binary operation. C<left_bracketing($n)>, C<right_bracketing($n)> and C<balanced_bracketing($n)> return the steps of a product of n factors; C<next_bracketing(\@word)> changes the word to the next bracketing (right to left, in lexicographic order) and returns 1, or returns 0 at the last. C<bracketing_count($n)> is the Catalan number C(n-1) as a string, or undef when it exceeds 64 bits. A bad step throws C<InvalidInput> named C<steps> with the position in the reason.

C<bracketing_length($n)> returns the checked unsigned 64-bit step count C<2*n-1>. It rejects zero, noninteger counts and overflow.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>.

=head1 LICENSE

Copyright Kevin J. Rice. Licensed under MIT OR Apache-2.0, at your option.

=cut
