package main;

use 5.020;
use strict;
use warnings;

use Test2::V0;
use Carp           qw(croak);
use Cwd            qw(abs_path);
use File::Basename qw(dirname);
use File::Spec;
use File::Temp               qw(tempfile);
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

# Given each export, the page has a linked index and a complete function section.
for my $name (@Math::RiceMath::Algebras::EXPORT_OK) {
    like( $doc, qr/^\|\s*\[`\Q$name\E`\]\(\#\w+\)\s*\|/xms, "API table documents $name" );
    my ($section) = $doc =~ /^\#\#\#\s+`\Q$name\E`\n(.*?)(?=^\#|\z)/xms;
    ok( defined $section, "section for $name" );
    for my $label ( 'In plain words', 'Call', 'Inputs', 'Result', 'Errors', 'Example', 'Method' ) {
        like( $section // q{}, qr/\*\*\Q$label\E:\*\*/xms, "$name has $label" );
    }
    like(
        $section // q{},
        qr/\|\s*Name\s*\|\s*Type\s*\|\s*Unit\s*\|\s*Meaning\s*\|\s*Limits\s*\|/xms,
        "$name has the input table"
    );
    like(
        $section // q{},
        qr/```perl\n.*?```\n\n```text\n/xms,
        "$name has a runnable example and output"
    );
}

my $words = read_file( File::Spec->catfile( $root, 'docs', 'pages', 'functions.md' ) );
while ( $words =~ /^(\*\*In\ plain\ words:\*\*[^\n]*)/xmsg ) {
    my $paragraph = $1;
    ok( index( $doc, $paragraph ) >= 0, 'shared plain words are copied exactly' );
}

# Given each Perl block, running it produces the following text block exactly.
my $examples = 0;
while ( $doc =~ /^```perl\n(.*?)^```\n(.*?)^```text\n(.*?)^```/xmsg ) {
    my ( $program, $between, $output ) = ( $1, $2, $3 );
    unlike( $between, qr/```/xms, 'each program has its own output block' );
    my ( $handle, $path ) = tempfile( SUFFIX => '.pl', UNLINK => 1 );
    print {$handle} $program or croak "Cannot write example: $!";
    close $handle            or croak "Cannot close example: $!";
    open my $run, '-|', $^X, '-I', File::Spec->catdir( $root, 'perl', 'lib' ), $path
        or croak "Cannot run example: $!";
    my $actual_output = do { local $/ = undef; <$run> };
    ok( close($run), 'page example exits successfully' );
    is( $actual_output, $output, 'page example output ' . ++$examples );
}
my $blocks = () = $doc =~ /^```perl\n/xmsg;
is( $examples, $blocks, 'every Perl example ran' );
ok( $examples >= @Math::RiceMath::Algebras::EXPORT_OK + 2, 'functions and both quick starts run' );

# Given the page, its user sections and absolute links stay in order.
my $previous = -1;
for my $heading (
    'Install',      'Quick start', 'Functions',     'Errors',
    'Number types', 'Accuracy',    'Release notes', 'Help',
    'Technical notes'
    )
{
    my $position = index $doc, "\n## $heading\n";
    ok( $position > $previous, "$heading is present in user order" );
    $previous = $position;
}
like(
    $doc,
    qr/\A\#\ Math::RiceMath::Algebras,\ for\ Perl\n\n\*\*Languages:\*\*/xms,
    'module title and language links start the page'
);
like( $doc, qr/<!--\ user-page\ -->\s*\z/xms, 'page checker marker ends the page' );
while ( $doc =~ /\]\(([^)]+)\)/xmsg ) {
    like( $1, qr/\A(?:https:\/\/|\#)/xms, 'link is absolute or within the page' );
}

done_testing;

1;
