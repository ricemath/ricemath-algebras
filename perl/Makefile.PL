use 5.020;
use strict;
use warnings;

use ExtUtils::MakeMaker;

WriteMakefile(
    NAME             => 'Math::RiceMath::Algebras',
    VERSION_FROM     => 'lib/Math/RiceMath/Algebras.pm',
    ABSTRACT_FROM    => 'lib/Math/RiceMath/Algebras.pm',
    MIN_PERL_VERSION => '5.020',
    TEST_REQUIRES    => { 'Test2::V0' => 0 },
    LICENSE          => 'mit',
    META_MERGE       => { 'meta-spec' => { version => 2 }, license => [qw(mit apache_2_0)] },
);
