package main;

use 5.020;
use strict;
use warnings;

use Test2::V0;
use Carp           qw(croak);
use Cwd            qw(abs_path);
use File::Basename qw(dirname);
use File::Find     qw(find);
use File::Spec;
use version ();

my $dist = abs_path( File::Spec->catdir( dirname(__FILE__), '..' ) );

sub read_file {
    my ($path) = @_;
    open my $handle, '<', $path or croak "Cannot read $path: $!";
    local $/ = undef;
    my $text = <$handle>;
    close $handle or croak "Cannot close $path: $!";
    return $text;
}

my @listed = split /\n/xms, read_file( File::Spec->catfile( $dist, 'MANIFEST' ) );
my @actual;
find(
    {   no_chdir => 1,
        wanted   => sub {
            return if !-f $File::Find::name;
            push @actual, File::Spec->abs2rel( $File::Find::name, $dist );
        },
    },
    $dist
);
is( [ sort @listed ], [ sort @actual ], 'MANIFEST lists every distribution file exactly once' );
for my $file (@listed) {
    ok( -f File::Spec->catfile( $dist, $file ), "MANIFEST entry exists: $file" );
}

require Math::RiceMath::Algebras;
pass('module loads');
ok( version::is_strict($Math::RiceMath::Algebras::VERSION), 'distribution version is strict' );
is( $Math::RiceMath::Algebras::VERSION, 'v0.1.1', 'distribution version is v0.1.1' );
my $cargo = read_file( File::Spec->catfile( $dist, '..', 'Cargo.toml' ) );
my ($version) = $cargo =~ /^version\s*=\s*"([^"]+)"/xms;
ok( defined $version, 'Cargo version found' );
is( $Math::RiceMath::Algebras::VERSION, $version, 'module version matches Cargo.toml' );
is( [ sort @Math::RiceMath::Algebras::EXPORT_OK ],
    [   qw(Signature associator basis_product commutator conj cos cosh cross7 div_left div_right
            dual_acos dual_acosh dual_asin dual_asinh dual_atan dual_atanh dual_cos dual_cosh
            dual_exp_m1 dual_ln_1p dual_powf dual_sin dual_sinh dual_sqrt dual_tan dual_tanh
            exp fit from_null_basis invalid inverse is_alternative is_associative
            is_commutative is_composition is_flexible is_zero_divisor_pair left_mul_matrix ln
            moufang_left moufang_middle moufang_right mul no_value norm powf right_mul_matrix
            scalar_type sin sinh split_cos split_from_polar split_polar split_quaternion_from_matrix
            split_quaternion_kind split_quaternion_to_matrix split_sin split_sqrt
            to_null_basis two_term_zero_divisors)
    ],
    'export list holds exactly the public names'
);

done_testing;

1;
