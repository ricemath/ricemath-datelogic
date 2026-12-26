package Math::RiceMath::Datelogic::Settings;

use strict;
use warnings;
use parent -norequire, 'Math::RiceMath::Datelogic::Handle';

our $VERSION = '0.1.0';

sub new {
    my ( $class, %option ) = @_;
    my $self = Math::RiceMath::Datelogic::settings_context_new();
    bless $self, $class;
    Math::RiceMath::Datelogic::settings_set_language( $self, $option{language} ) if defined $option{language};
    Math::RiceMath::Datelogic::settings_set_date_order( $self, $option{us_order} ? 1 : 0 ) if exists $option{us_order};
    my $holiday = $option{holidays} // {};
    Math::RiceMath::Datelogic::settings_context_add_holiday( $self, $_, $holiday->{$_} ) for sort keys %{$holiday};
    if ( defined $option{working_day} ) {
        my ( $start, $end ) = map { _seconds($_) } @{ $option{working_day} };
        Math::RiceMath::Datelogic::settings_set_working_day( $self, $start, $end );
    }
    return $self;
}

sub _seconds {
    my ($value) = @_;
    return $value if defined $value && $value =~ /\A\d+\z/;
    my @part = defined $value ? $value =~ /\A(\d\d):(\d\d)(?::(\d\d))?\z/ : ();
    return $part[0] * 3600 + $part[1] * 60 + ( $part[2] // 0 ) if @part;
    return Math::RiceMath::Datelogic::Error->throw( kind => 'invalid-argument', argument => 'working_day', reason => 'not-a-time' );
}

1;

__END__

=head1 NAME

Math::RiceMath::Datelogic::Settings - language, date order, holidays and working day

=head1 SYNOPSIS

  my $settings = Math::RiceMath::Datelogic::Settings->new(
      language    => 'en',
      us_order    => 1,
      holidays    => { '2040-12-25' => 'Christmas' },
      working_day => [ '08:00', '17:00' ],
  );

=cut
