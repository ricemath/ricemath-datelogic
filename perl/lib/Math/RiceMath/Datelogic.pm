package Math::RiceMath::Datelogic;

use strict;
use warnings;
use Exporter 'import';
use File::Basename qw(dirname);
use File::Spec;
use FFI::Platypus 2.00;
use FFI::Platypus::Buffer qw(scalar_to_buffer);
use Math::BigInt;
use Scalar::Util qw(blessed looks_like_number);
use Math::RiceMath::Datelogic::Error;
use Math::RiceMath::Datelogic::DateTime;
use Math::RiceMath::Datelogic::Handle;
use Math::RiceMath::Datelogic::Settings;
use Math::RiceMath::Datelogic::Functions;

our $VERSION = '0.1.0';
our (@EXPORT_OK, %EXPORT_TAGS);

my $ERR        = 'Math::RiceMath::Datelogic::Error';
my $DT         = 'Math::RiceMath::Datelogic::DateTime';
my %SPECS      = %Math::RiceMath::Datelogic::Functions::SPECS;
my @REASONS    = @Math::RiceMath::Datelogic::Functions::REASONS;
my %STATUS     = (1        => 'null-pointer', 2 => 'invalid-utf8', 3 => 'buffer-too-small', 4 => 'error', 5 => 'panic');
my %EXTRA      = (-1       => 'pattern-invalid-regex', -2 => 'pattern-no-match');
my %CLASS      = (settings => 'Math::RiceMath::Datelogic::Settings');
my @DIFFERENCE = qw(years months weeks days hours minutes seconds);
my %CELL       = (int64_t => ['q', 8], int32_t => ['l', 4], uint32_t => ['L', 4], size_t => ['Q', 8], double => ['d', 8]);
my %BITS       = (int64_t => 64, int32_t => 32, uint32_t => 33, size_t => 64);
my $FFI;
my %FUNCTION;

sub _fail {
    my ($kind, $argument, $reason) = @_;
    return $ERR->throw(kind => $kind, argument => $argument, reason => $reason);
}

sub _ffi {
    return $FFI if $FFI;
    my $file = {MSWin32 => 'ricemath_datelogic_capi.dll', darwin => 'libricemath_datelogic_capi.dylib'}->{$^O}
      // 'libricemath_datelogic_capi.so';
    my $here = dirname(File::Spec->rel2abs(__FILE__));
    my @path = (
        $ENV{RM_DATELOGIC_LIBRARY} // (),
        File::Spec->catfile($here, 'Datelogic', $file),
        map { File::Spec->catfile($here, (File::Spec->updir) x 4, 'target', $_, $file) } qw(release debug)
    );
    my ($found) = grep { -f } @path;
    _fail('library-not-found', undef, $file) if !$found;
    $FFI = FFI::Platypus->new(api => 2, lib => [$found]);
    return $FFI;
}

sub _int {
    my ($value, $name, $bits) = @_;
    _fail('invalid-argument', $name, 'not-an-integer') if !defined $value || ref $value || $value !~ /\A-?[0-9]+\z/;
    my $limit = Math::BigInt->new(2)->bpow($bits - 1);
    my $big   = Math::BigInt->new($value);
    _fail('invalid-argument', $name, 'out-of-range') if $big < -$limit || $big >= $limit;
    return 0 + $value;
}

sub _datetime_in {
    my ($value, $name) = @_;
    $value = $DT->parse($value) if defined $value && !ref $value && $value =~ /\A-?\d+-\d\d-\d\d/;
    _fail('invalid-argument', $name, 'not-a-date-time') if !blessed $value || !$value->isa($DT);
    my @field = $value->fields;
    $field[$_] = _int($field[$_], $name, $_ ? 32 : 64) for 0 .. $#field;
    return pack 'q l7 x4', @field;
}

sub _difference_in {
    my ($value, $name) = @_;
    _fail('invalid-argument', $name, 'not-a-difference') if ref $value ne 'HASH';
    my %known = map { $_ => 1 } @DIFFERENCE;
    _fail('invalid-argument', $name, 'unknown-field') if grep { !$known{$_} } keys %{$value};
    return pack 'q7', map { _int($value->{$_} // 0, $name, 64) } @DIFFERENCE;
}

sub _text_in {
    my ($value, $name) = @_;
    _fail('invalid-argument', $name, 'not-a-string') if !defined $value || ref $value;
    my $bytes = "$value";
    utf8::encode($bytes);
    return $bytes;
}

sub _pointer {
    my ($buffer)  = @_;
    my ($pointer) = scalar_to_buffer($$buffer);
    return $pointer;
}

# The C arguments of one input of the spec, and the objects that must stay alive during the call.
sub _arg_in {
    my ($kind, $name, $value, $closing, $keep) = @_;
    if ($kind eq 'text_in') {
        my $bytes = _text_in($value, $name) . "\0";
        push @{$keep}, \$bytes;
        return (_pointer(\$bytes), length($bytes) - 1);
    }
    if ($kind eq 'ints_in') {
        _fail('invalid-argument', $name, 'not-a-list') if ref $value ne 'ARRAY';
        my @number = map { _int($_, $name, 64) } @{$value};
        my $bytes  = pack 'q*', @number, 0;
        push @{$keep}, \$bytes;
        return (_pointer(\$bytes), scalar @number);
    }
    if ($kind eq 'dt_in') {
        $value = $DT->now if !defined $value && $name =~ /\A(?:now|today)\z/;
        my $bytes = _datetime_in($value, $name);
        push @{$keep}, \$bytes;
        return _pointer(\$bytes);
    }
    if ($kind eq 'diff_in') {
        my $bytes = _difference_in($value, $name);
        push @{$keep}, \$bytes;
        return _pointer(\$bytes);
    }
    if ($kind eq 'handle_in') {
        _fail('invalid-argument', $name, 'not-a-handle')     if !blessed $value || !$value->isa('Math::RiceMath::Datelogic::Handle');
        _fail('closed',           $name, 'handle-is-closed') if !defined $value->pointer && !$closing;
        return $value->pointer // 0;
    }
    my ($ctype) = $kind =~ /:(\w+)\z/;
    return 0 + $value                                if $ctype eq 'double' && looks_like_number($value);
    _fail('invalid-argument', $name, 'not-a-number') if $ctype eq 'double';
    my $number = _int($value, $name, $BITS{$ctype});
    _fail('invalid-argument', $name, 'out-of-range') if $ctype =~ /\A(?:uint32_t|size_t)\z/ && $number < 0;
    return $number;
}

sub _arg_out {
    my ($kind, $name, $size, $needed, $outs) = @_;
    my ($buffer, @extra);
    if ($kind eq 'text_out' || $kind eq 'dt_list_out') {
        $buffer = "\0" x ($kind eq 'text_out' ? $size : $size * 40);
        @extra  = ($size, _pointer($needed));
    }
    else {
        my ($ctype) = $kind =~ /:(\w+)\z/;
        $buffer = "\0" x
          ($kind eq 'dt_out' ? 40 : $kind eq 'diff_out' ? 56 : $kind eq 'bool_out' ? 4 : $kind eq 'handle_out' ? 8 : $CELL{$ctype}[1]);
    }
    push @{$outs}, [$kind, $name, \$buffer];
    return (_pointer(\$buffer), @extra);
}

sub _result {
    my ($kind, $name, $buffer, $count) = @_;
    return _text_out(${$buffer}, $count)                                           if $kind eq 'text_out';
    return [map { _datetime_out(substr ${$buffer}, $_ * 40, 40) } 0 .. $count - 1] if $kind eq 'dt_list_out';
    return _datetime_out(${$buffer})                                               if $kind eq 'dt_out';
    return {map { ($DIFFERENCE[$_] => (unpack 'q7', ${$buffer})[$_]) } 0 .. 6}     if $kind eq 'diff_out';
    return (unpack 'l', ${$buffer}) ? 1 : 0                                        if $kind eq 'bool_out';
    if ($kind eq 'handle_out') {
        my $class = $CLASS{$name} // 'Math::RiceMath::Datelogic::Handle';
        return $class->from_pointer($name, unpack 'Q', ${$buffer});
    }
    my ($ctype) = $kind =~ /:(\w+)\z/;
    return unpack $CELL{$ctype}[0], ${$buffer};
}

sub _text_out {
    my ($buffer, $count) = @_;
    my $text = substr $buffer, 0, $count;
    utf8::decode($text);
    return $text;
}

sub _datetime_out {
    my ($bytes) = @_;
    my %field;
    @field{qw(year month day hour minute second offset_seconds zone_index)} = unpack 'q l7', $bytes;
    return $DT->new(%field);
}

sub _function {
    my ($name) = @_;
    return $FUNCTION{$name} //= _ffi()->function("rm_datelogic_$name" => $SPECS{$name}[2], 'sint32');
}

sub _attempt {
    my ($name, $args, $closing, $capacity, $needed) = @_;
    my ($spec, $raw) = @{$SPECS{$name}};
    my (@c,    @outs, @keep);
    my @values = @{$args};
    my $size   = _max($capacity, unpack('Q', ${$needed}), 1);
    for my $item (@{$spec}) {
        my ($kind, $arg_name) = @{$item};
        if ($kind =~ /_in\z/ || $kind =~ /\Anum_in:/) {
            push @c, _arg_in($kind, $arg_name, shift @values, $closing, \@keep);
        }
        else {
            push @c, _arg_out($kind, $arg_name, $size, $needed, \@outs);
        }
    }
    my $detail = "\0" x 12;
    push @c, _pointer(\$detail);
    my $status = _function($name)->call(@c);
    return ($status, $detail, \@outs);
}

sub _max {
    my ($first, @rest) = @_;
    for my $n (@rest) { $first = $n if $n > $first }
    return $first;
}

sub _call {
    my ($name, $args, $closing) = @_;
    my $needed = pack 'Q', 0;
    my ($status, $detail, $outs) = _attempt($name, $args, $closing, 256, \$needed);
    ($status, $detail, $outs) = _attempt($name, $args, $closing, 0, \$needed) if $status == 3 && unpack 'Q', $needed;
    if ($status != 0) {
        my (undef, $index, $reason) = unpack 'l3', $detail;
        my $raw      = $SPECS{$name}[1];
        my $argument = $index >= 0 && $index < @{$raw} ? $raw->[$index] =~ s/_length\z//r : undef;
        my $text     = q{};
        $text = $EXTRA{$reason} // ($reason >= 0 && $reason < @REASONS ? $REASONS[$reason] : $reason) if $status == 4;
        _fail($STATUS{$status} // "status-$status", $argument, $text);
    }
    my @result = map { _result(@{$_}, unpack 'Q', $needed) } @{$outs};
    return @result == 1 ? $result[0] : @result;
}

sub _install {
    for my $name (sort keys %SPECS) {
        no strict 'refs';    ## no critic (ProhibitNoStrict)
        *{$name} = sub { return _call($name, [@_]) };
        push @EXPORT_OK, $name;
    }
    %EXPORT_TAGS = (all => [@EXPORT_OK]);
    return;
}

_install();

1;

__END__

=head1 NAME

Math::RiceMath::Datelogic - date logic over the C library of ricemath-datelogic

=head1 SYNOPSIS

  use Math::RiceMath::Datelogic qw(calendar_weekday);
  print calendar_weekday( 2040, 2, 29 ), "\n";

=head1 DESCRIPTION

One function for each function of the C library, with the name of the C function without the
prefix C<rm_datelogic_>. The package has no date logic of its own. When a function that needs the
present time gets C<undef> or no value for C<now> or C<today>, it takes the clock of the system
(UTC, whole seconds). An error is an object of C<Math::RiceMath::Datelogic::Error>. See the page
F<README.md> of the distribution.

=cut
