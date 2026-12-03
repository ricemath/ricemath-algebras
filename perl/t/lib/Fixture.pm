package Fixture;

use 5.020;
use strict;
use warnings;

use Carp           qw(croak);
use Cwd            qw(abs_path);
use Exporter       qw(import);
use File::Basename qw(dirname);
use File::Spec;

our $VERSION   = '0.1.0';
our @EXPORT_OK = qw(
    read_table rows_of num nums exact sig_gammas within_bound bound_of close_to eps
);

my @UP  = ( q{..}, q{..}, q{..} );
my $DIR = abs_path( File::Spec->catdir( dirname(__FILE__), @UP, 'tests', 'fixtures' ) );

# The rows of tests/fixtures/<name> as hash refs (column name => text field).
sub read_table {
    my ($name) = @_;
    my $path = File::Spec->catfile( $DIR, $name );
    open my $handle, '<', $path or croak "Cannot read $path: $!";
    my ( @columns, @rows );
    while ( my $line = <$handle> ) {
        chomp $line;
        next if $line =~ /\A\#/xms;
        my @fields = split /\t/xms, $line, -1;
        if ( !@columns ) {
            @columns = @fields;
            next;
        }
        croak "$name: bad row $line" if @fields != @columns;
        my %row;
        @row{@columns} = @fields;
        push @rows, \%row;
    }
    close $handle or croak "Cannot close $path: $!";
    return \@rows;
}

sub rows_of {
    my ( $rows, $function ) = @_;
    return [ grep { $_->{function} eq $function } @{$rows} ];
}

# A number field: "nan" and "inf" parse; "-" is undef.
sub num {
    my ($field) = @_;
    return if $field eq q{-};
    return 9**9**9 if $field =~ /\A\+?inf\z/xms;
    return -9**9**9 if $field =~ /\A-inf\z/xms;
    return 9**9**9 / 9**9**9 if $field eq 'nan';
    croak "bad number $field" if $field !~ /\A[-+]?[0-9.]+(?:[eE][-+]?[0-9]+)?\z/xms;
    return 0 + $field;
}

# The numbers of a field with ";" between them ("-" is none).
sub nums {
    my ($field) = @_;
    return [] if $field eq q{-};
    return [ map { num($_) } split /;/xms, $field ];
}

# The exact integers of a field (as text, so the digits stay exact).
sub exact {
    my ($field) = @_;
    return [] if $field eq q{-};
    return [ split /;/xms, $field ];
}

# The gamma list of a signature field "m:g1,...,gm" ("-" is the reals).
sub sig_gammas {
    my ($field) = @_;
    return [] if $field eq q{-};
    my ( undef, $gammas ) = split /:/xms, $field, 2;
    croak "bad signature $field" if !defined $gammas;
    return [ grep { length } split /,/xms, $gammas ];
}

# "err <= bound" (false for NaN).
sub within_bound {
    my ( $err, $bound ) = @_;
    return $err <= $bound ? 1 : 0;
}

# The machine epsilon of a kind.
sub eps {
    my ($kind) = @_;
    return $kind eq 'f32' ? 2**-23 : 2**-52;
}

# The bound of component i: k * eps * scale_i (one scale value serves every component).
sub bound_of {
    my ( $scales, $i, $k, $eps ) = @_;
    my $scale = $scales->[$i] // $scales->[0] // 0;
    return $k * $eps * $scale;
}

# |a - b| <= k * eps * max(1, |b|).
sub close_to {
    my ( $x, $y, $k, $kind ) = @_;
    my $mag = abs $y;
    return within_bound( abs( $x - $y ), $k * eps($kind) * ( $mag > 1 ? $mag : 1 ) );
}

1;

__END__

=head1 NAME

Fixture - the fixture reader and the tolerance checks of the Perl tests

=head1 SYNOPSIS

    use Fixture qw(read_table rows_of within_bound);
    my $rows = read_table('exact.tsv');

=head1 DESCRIPTION

Reads a file of F<tests/fixtures>: the lines that begin with C<#> are skipped,
the first other line names the columns, the fields are separated by tabs. The
checks are the ones of F<tests/common/mod.rs>.

=head1 FUNCTIONS

=head2 read_table( $name )

The rows of the file as an array ref of hash refs.

=head2 rows_of( $rows, $function )

The rows of one function.

=head2 num, nums, exact, sig_gammas

Parse a field. C<-> is none; C<nan> and C<inf> parse.

=head2 within_bound, bound_of, close_to, eps

The tolerance checks.

=cut
