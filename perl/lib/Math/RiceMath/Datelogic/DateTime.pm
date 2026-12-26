package Math::RiceMath::Datelogic::DateTime;

use strict;
use warnings;
use overload '""' => \&iso, 'eq' => sub { "$_[0]" eq "$_[1]" }, fallback => 1;
use Math::RiceMath::Datelogic::Error;

our $VERSION = '0.1.0';
my @FIELD = qw(year month day hour minute second offset_seconds zone_index);
my $ISO   = qr/\A(-?\d+)-(\d\d)-(\d\d)(?:[T ](\d\d):(\d\d):(\d\d))?(Z|[+-]\d\d:\d\d)?\z/a;

sub new {
    my ($class, %field) = @_;
    my %self = (month => 1, day => 1, hour => 0, minute => 0, second => 0, offset_seconds => 0, zone_index => 0);
    for my $name (keys %field) {
        Math::RiceMath::Datelogic::Error->throw(kind => 'invalid-argument', argument => $name, reason => 'unknown-field')
          if !grep { $_ eq $name } @FIELD;
        $self{$name} = $field{$name};
    }
    return bless \%self, $class;
}

sub parse {
    my ($class, $text) = @_;
    my @part = defined $text && !ref $text ? $text =~ $ISO : ();
    Math::RiceMath::Datelogic::Error->throw(kind => 'invalid-argument', argument => 'date', reason => 'not-iso-text') if !@part;
    my ($y, $mo, $d, $h, $mi, $s, $zone) = @part;
    my $offset = 0;
    if (defined $zone && $zone ne 'Z') {
        $offset = (substr($zone, 1, 2) * 3600 + substr($zone, 4, 2) * 60) * (substr($zone, 0, 1) eq '-' ? -1 : 1);
    }
    return $class->new(
        year           => $y,
        month          => $mo,
        day            => $d,
        hour           => $h  // 0,
        minute         => $mi // 0,
        second         => $s  // 0,
        offset_seconds => $offset
    );
}

sub now {
    my ($class) = @_;
    my ($s, $mi, $h, $d, $mo, $y) = gmtime time;
    return $class->new(year => $y + 1900, month => $mo + 1, day => $d, hour => $h, minute => $mi, second => $s);
}

sub year           { return $_[0]{year} }
sub month          { return $_[0]{month} }
sub day            { return $_[0]{day} }
sub hour           { return $_[0]{hour} }
sub minute         { return $_[0]{minute} }
sub second         { return $_[0]{second} }
sub offset_seconds { return $_[0]{offset_seconds} }
sub zone_index     { return $_[0]{zone_index} }

sub fields {
    my ($self) = @_;
    return map { $self->{$_} } @FIELD;
}

sub iso {
    my ($self) = @_;
    my $o      = $self->{offset_seconds};
    my $zone   = $o == 0 ? 'Z' : sprintf '%s%02d:%02d', $o < 0 ? '-' : '+', abs($o) / 3600, abs($o) % 3600 / 60;
    return sprintf '%04d-%02d-%02dT%02d:%02d:%02d%s', @{$self}{qw(year month day hour minute second)}, $zone;
}

1;

__END__

=head1 NAME

Math::RiceMath::Datelogic::DateTime - a date and a time of day

=head1 DESCRIPTION

A value with the accessors C<year>, C<month>, C<day>, C<hour>, C<minute>, C<second>,
C<offset_seconds> and C<zone_index>. In text, it is the ISO text C<2040-03-07T00:00:00Z>.

=cut
