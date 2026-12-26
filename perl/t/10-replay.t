use strict;
use warnings;
use FindBin;
use lib "$FindBin::Bin/lib";
use File::Temp qw(tempfile);
use File::Find;
use File::Basename qw(dirname basename);
use JSON::PP;
use Test2::V0;
use Math::RiceMath::Datelogic qw(:all);
use Datelogic::Test qw(repo_root slurp scenario_texts first_date);

# Given scenarios of all families, when they are replayed, then each result equals the Rust result.
my $root    = repo_root();
my $adapter = "$root/target/debug/datelogic-adapter";
my $minimum = 300;
my $per     = 12;
my ( @dates, %family, @files );
find( { wanted => sub { push @files, $File::Find::name if /\.feature\z/ }, no_chdir => 1 }, "$root/spec/features" );
for my $path ( sort @files ) {
    my @found = grep { defined } map { first_date($_) } scenario_texts( slurp($path) );
    next if !@found;
    push @dates, @found[ 0 .. ( $per < @found ? $per : scalar @found ) - 1 ];
    $family{ basename( dirname($path) ) } = 1;
}
ok( @dates >= $minimum, 'at least 300 scenarios: ' . scalar @dates );
ok( keys %family >= 3, 'dates of at least 3 families: ' . join q{,}, sort keys %family );

sub requests {
    my ($f) = @_;
    my ( $y, $mo, $d, $h, $mi, $s ) = map { 0 + $_ } @{$f};
    my @item = (
        [ 'leap-year',     [$y] ],
        [ 'days-in-month', [ $y, $mo ] ],
        [ 'weekday',       [ [ $y, $mo, $d ] ] ],
        [ 'day-number',    [ [ $y, $mo, $d ] ] ],
        [ 'epoch-seconds', [ [ $y, $mo, $d, $h, $mi, $s ] ] ],
        [ 'validate-date', [ [ $y, $mo, $d, $h, $mi, $s ] ] ],
    );
    return map { { op => 'calendar.call', function => $_->[0], profile => 'calendar', args => $_->[1] } } @item;
}

sub perl_results {
    my ($f) = @_;
    my ( $y, $mo, $d, $h, $mi, $s ) = @{$f};
    my $wide  = Math::RiceMath::Datelogic::DateTime->new( year => $y, month => $mo, day => $d, hour => $h, minute => $mi, second => $s );
    my @calls = (
        sub { calendar_is_leap_year($y) },
        sub { calendar_days_in_month( $y, $mo ) },
        sub { calendar_weekday( $y, $mo, $d ) },
        sub { calendar_day_number( $y, $mo, $d ) },
        sub { calendar_epoch_seconds($wide) },
        sub { calendar_is_valid_date_time($wide) },
    );
    return map {
        my $value = eval { $_->() };
        $@ ? { completed => 0 } : { completed => 1, value => 0 + $value }
    } @calls;
}

my ( $fh, $name ) = tempfile( UNLINK => 1 );
print {$fh} JSON::PP->new->encode( { family => 'calendar', requests => [ map { requests($_) } @dates ] } );
close $fh or die "cannot close $name: $!";
my $output = do { local $ENV{TZ} = 'Etc/UTC'; local $ENV{LC_ALL} = 'C.UTF-8'; qx{"$adapter" < "$name"} };
is( $? >> 8, 0, 'the adapter ran' );
my $results = JSON::PP->new->decode($output)->{results};

my $bad = 0;
for my $i ( 0 .. $#dates ) {
    my @mine   = perl_results( $dates[$i] );
    my @theirs = @{$results}[ 6 * $i .. 6 * $i + 5 ];
    for my $k ( 0 .. 5 ) {
        my ( $a, $b ) = ( $mine[$k], $theirs[$k] );
        my $same = ( $a->{completed} xor !$b->{completed} ) && ( !$a->{completed} || $a->{value} == 0 + $b->{value} );
        next if $same;
        $bad++;
        diag( "date @{$dates[$i]} call $k differs" );
    }
}
is( $bad, 0, 'each Perl result equals the Rust result' );
done_testing;
