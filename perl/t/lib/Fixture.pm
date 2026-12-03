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
our @EXPORT_OK = qw(read_table rows_of num within_bound close_to eps);

my $DIR = abs_path( File::Spec->catdir( dirname(__FILE__), q{..}, q{..}, q{..}, 'tests', 'fixtures' ) );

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

sub num {
    my ($field) = @_;
    return if $field eq q{-};
    return 9**9**9 if $field =~ /\A\+?inf\z/xms;
    return -9**9**9 if $field =~ /\A-inf\z/xms;
    return 9**9**9 / 9**9**9 if $field eq 'nan';
    croak "bad number $field" if $field !~ /\A[-+]?[0-9.]+(?:[eE][-+]?[0-9]+)?\z/xms;
    return 0 + $field;
}

sub within_bound {
    my ( $err, $bound ) = @_;
    return $err <= $bound ? 1 : 0;
}

sub eps { return $_[0] eq 'f32' ? 2**-23 : 2**-52 }

# |a - b| <= k * eps * max(1, |b|), as in tests/common/mod.rs.
sub close_to {
    my ( $x, $y, $k, $kind ) = @_;
    my $mag = abs $y;
    return within_bound( abs( $x - $y ), $k * eps($kind) * ( $mag > 1 ? $mag : 1 ) );
}

1;

__END__

=head1 NAME

Fixture - the fixture reader and the tolerance checks of the Perl tests

=head1 DESCRIPTION

Reads a file of F<tests/fixtures>: C<#> lines are skipped, the first other line
names the columns, fields are tab separated.

=head1 FUNCTIONS

=head2 read_table, rows_of, num

The rows as hash refs, the rows of one function, and a number field (C<->
is undef; C<nan> and C<inf> parse).

=head2 within_bound, close_to, eps

The tolerance checks of F<tests/common/mod.rs>.

=cut
