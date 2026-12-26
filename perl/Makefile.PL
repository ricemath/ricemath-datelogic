use strict;
use warnings;
use ExtUtils::MakeMaker;
use File::Spec;

# The C library is in the environment variable RM_DATELOGIC_LIBRARY, or in target/release of the
# repository (cargo build --release -p ricemath-datelogic-capi). It is installed next to the module.
my %library = (
    MSWin32 => 'ricemath_datelogic_capi.dll',
    darwin  => 'libricemath_datelogic_capi.dylib',
);
my $file  = $library{$^O}              // 'libricemath_datelogic_capi.so';
my $built = $ENV{RM_DATELOGIC_LIBRARY} // File::Spec->catfile(File::Spec->updir, 'target', 'release', $file);
my %pm    = map { $_ => '$(INST_LIB)/' . substr $_, 4 } glob 'lib/Math/RiceMath/*.pm lib/Math/RiceMath/Datelogic/*.pm';
$pm{$built} = "\$(INST_LIB)/Math/RiceMath/Datelogic/$file" if -f $built;
die "Makefile.PL: the C library is not built; run: cargo build --release -p ricemath-datelogic-capi\n" if !-f $built;

WriteMakefile(
    NAME             => 'Math::RiceMath::Datelogic',
    VERSION_FROM     => 'lib/Math/RiceMath/Datelogic.pm',
    ABSTRACT         => 'Date logic over the C library of ricemath-datelogic',
    LICENSE          => 'open_source',
    MIN_PERL_VERSION => '5.016',
    PREREQ_PM        => {'FFI::Platypus' => '2.00', 'Math::BigInt' => 0},
    TEST_REQUIRES    => {'Test2::V0'     => 0},
    PM               => \%pm,
    test             => {TESTS => 't/*.t'},
);
