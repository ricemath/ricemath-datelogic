use strict;
use warnings;
use Test2::V0;
use Math::RiceMath::Datelogic qw(:all);
use Math::RiceMath::Datelogic::Functions;

my %SPECS = %Math::RiceMath::Datelogic::Functions::SPECS;

# Given an input that the library rejects, when a function is called, then the caller gets the
# error kind and the argument name, and the process does not stop.
my $error = dies { calendar_days_in_month( 2040, 13 ) };
isa_ok( $error, ['Math::RiceMath::Datelogic::Error'], 'a library error is an object' );
is( [ $error->kind, $error->argument ], [ 'error', undef ], 'kind of a typed error' );
ok( length $error->reason, 'the typed error has a reason: ' . $error->reason );

$error = dies { calendar_days_in_month( 2**70, 1 ) };
is( [ $error->kind, $error->argument, $error->reason ], [ 'invalid-argument', 'year', 'not-an-integer' ], 'a number outside the range' );
$error = dies { calendar_days_in_month( '9223372036854775808', 1 ) };
is( [ $error->kind, $error->argument, $error->reason ], [ 'invalid-argument', 'year', 'out-of-range' ], 'a number outside 64 bits' );
like( "$error", qr/invalid-argument.*year/, 'the error has text' );

# One invalid input for each function that has an input: a value of the wrong kind in each argument.
my %bad = (
    text_in   => {},
    ints_in   => ['x'],
    dt_in     => 'x',
    diff_in   => 'x',
    handle_in => 'x',
);
my $checked = 0;
for my $name ( sort keys %SPECS ) {
    my @in = grep { $_->[0] =~ /_in\z|\Anum_in:/ } @{ $SPECS{$name}[0] };
    next if !@in;
    my @args = map { $bad{ $_->[0] } // 'x' } @in;
    my $caught = dies { Math::RiceMath::Datelogic->can($name)->(@args) };
    ok( ref $caught && $caught->isa('Math::RiceMath::Datelogic::Error'), "$name rejects an invalid input" ) or next;
    is( $caught->kind, 'invalid-argument', "$name: kind" );
    is( $caught->argument, $in[0][1], "$name: argument" );
    $checked++;
}
ok( $checked > 100, "functions checked: $checked" );

# A freed handle gives the kind closed; the process goes on.
my $settings = Math::RiceMath::Datelogic::Settings->new( language => 'en' );
$settings->close;
$settings->close;
$error = dies { settings_set_language( $settings, 'de' ) };
is( [ $error->kind, $error->argument ], [ 'closed', 'handle' ], 'a closed handle' );
is( calendar_days_in_year(2040), 366, 'the process goes on' );

# The reason codes are the codes of the library.
for my $number ( 0 .. $#Math::RiceMath::Datelogic::Functions::REASONS ) {
    my $code = $Math::RiceMath::Datelogic::Functions::REASONS[$number];
    is( error_error_from_code($code), $number, "reason $code" );
}
done_testing;
