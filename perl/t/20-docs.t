package main;

use 5.020;
use strict;
use warnings;

use Test2::V0;
use Carp           qw(croak);
use Cwd            qw(abs_path);
use File::Basename qw(dirname);
use File::Spec;
use Math::RiceMath::Algebras ();

my $root = abs_path( File::Spec->catdir( dirname(__FILE__), '..', '..' ) );

sub read_file {
    my ($path) = @_;
    open my $handle, '<', $path or croak "Cannot read $path: $!";
    local $/ = undef;
    my $text = <$handle>;
    close $handle or croak "Cannot close $path: $!";
    return $text;
}

my $doc    = read_file( File::Spec->catfile( $root, 'docs', 'perl.md' ) );
my $script = File::Spec->catfile( $root, 'perl', 'examples', 'example.pl' );
my ($code) = $doc =~ /^```perl\n(.*?)^```/xms;
is( $code, read_file($script), 'document Perl block equals the example script' );
my $marker = '<!-- expected output of perl/examples/example.pl -->';
my ( undef, $after_marker ) = split /\Q$marker\E/xms, $doc, 2;
my ($expected) = ( $after_marker // q{} ) =~ /\A\s*```text\n(.*?)^```/xms;
ok( defined $expected, 'document has the marked expected output block' );

open my $child, '-|', $^X, '-I', File::Spec->catdir( $root, 'perl', 'lib' ), $script
    or croak "Cannot run example: $!";
my @actual  = <$child>;
my $success = close $child;
ok( $success, 'example exits successfully' );
my @expected = split /\n/xms, $expected // q{};
chomp @actual;
my $count = @actual > @expected ? scalar @actual : scalar @expected;

for my $index ( 0 .. $count - 1 ) {
    is( $actual[$index], $expected[$index], 'example output line ' . ( $index + 1 ) );
}

for my $name (@Math::RiceMath::Algebras::EXPORT_OK) {
    like( $doc, qr/^\|\s*`\Q$name\E`\s*\|/xms, "API table documents $name" );
}

done_testing;

1;
