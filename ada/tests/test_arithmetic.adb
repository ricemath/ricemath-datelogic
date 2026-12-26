with AUnit.Assertions;
with Ricemath_Datelogic.Calendar;
with Ricemath_Datelogic.Arithmetic;

package body Test_Arithmetic is
   use AUnit.Assertions;
   use Ricemath_Datelogic;
   use Ricemath_Datelogic.Calendar;
   use Ricemath_Datelogic.Arithmetic;

   function At_Date (Y, M, D, H, Mi, S : Int) return Int is (Epoch_Seconds (Y, M, D, H, Mi, S).Value);

   function Only (Index : Positive; Value : Int) return Interval_Fields is
      R : Interval_Fields := [others => 0];
   begin
      R (Index) := Value;
      return R;
   end Only;

   procedure Names (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (From_Name ("exact") = (True, Exact) and then From_Name ("semi") = (True, Semi)
              and then From_Name ("approx") = (True, Approx) and then From_Name ("business") = (True, Business)
              and then From_Name ("bsemi") = (True, Business_Semi) and then From_Name ("bapprox") = (True, Business_Approx),
              "all six names");
      Assert (not From_Name ("").Found and then not From_Name ("Exact").Found and then not From_Name ("exact ").Found,
              "unknown names give none");
   end Names;

   procedure Sizes (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (Check_Size ([others => 0]).State = Ok, "zero");
      Assert (Check_Size (Only (1, 10_000)).State = Ok and then Check_Size (Only (1, -10_000)).State = Ok, "limit year");
      Assert (Check_Size (Only (1, 10_001)).State = Failed and then Check_Size (Only (1, -10_001)).State = Failed, "over year");
      Assert (Check_Size (Only (7, 316_224_000_000)).State = Ok and then Check_Size (Only (7, 316_224_000_001)).State = Failed,
              "seconds limit");
      Assert (Check_Size (Only (3, Int'First)).State = Failed, "most negative value does not overflow");
   end Sizes;

   procedure Interrupts (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (not Range_Interrupts ([others => 0], False), "zero");
      Assert (Range_Interrupts (Only (1, 1), False) and then Range_Interrupts (Only (4, 1), False), "upward: year and day");
      Assert (not Range_Interrupts (Only (5, 1), False), "upward: clock part gives a normal rejection");
      Assert (Range_Interrupts (Only (3, 1), True), "downward: week");
      Assert (not Range_Interrupts (Only (4, 1), True), "downward: day gives a normal rejection");
      Assert (Range_Interrupts (Only (1, -1), True), "downward after a subtract of a negative year");
      Assert (Range_Interrupts (Only (1, Int'Last), False), "large value does not overflow");
   end Interrupts;

   procedure Adding (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Jan31 : constant Int := At_Date (2024, 1, 31, 10, 20, 30);
   begin
      Assert (Add_Fields (Jan31, Only (2, 1), False).Seconds = At_Date (2024, 2, 29, 10, 20, 30), "month end clamps in a leap year");
      Assert (Add_Fields (At_Date (2023, 1, 31, 0, 0, 0), Only (2, 1), False).Seconds = At_Date (2023, 2, 28, 0, 0, 0),
              "month end clamps in a common year");
      Assert (Add_Fields (At_Date (2024, 2, 29, 0, 0, 0), Only (1, 1), False).Seconds = At_Date (2025, 2, 28, 0, 0, 0),
              "leap day plus one year");
      Assert (Add_Fields (Jan31, Only (2, 1), True).Seconds = At_Date (2023, 12, 31, 10, 20, 30), "subtract a month");
      Assert (Add_Fields (Jan31, Only (3, 1), False).Seconds = Jan31 + 7 * 86_400, "one week");
      Assert (Add_Fields (Jan31, [0, 0, 0, 1, -24, 0, 0], False).Seconds = Jan31, "fields that cancel");
      Assert (Add_Fields (At_Date (2024, 12, 31, 23, 59, 59), Only (7, 1), False).Seconds = At_Date (2025, 1, 1, 0, 0, 0),
              "year change");
   end Adding;

   procedure Invalid_Inputs (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      procedure Bad (R : Instant_Result) is
      begin
         Assert (R.Status.State = Failed and then Reason_Text (R.Status) = "SetInvalidArguments"
                 and then Argument_Name (R.Status)'Length > 0, "bad add_fields");
      end Bad;
   begin
      Assert (From_Name ("nope").Found = False, "from_name: unknown name");
      Assert (Reason_Text (Check_Size (Only (2, 120_001))) = "SetInvalidArguments"
              and then Argument_Name (Check_Size (Only (2, 120_001))) = "interval", "check_size");
      Assert (Range_Interrupts (Only (1, Int'First), True) = Range_Interrupts (Only (1, Int'First), True), "range_interrupts has no bad input");
      Bad (Add_Fields (At_Date (9999, 12, 31, 23, 59, 59), Only (7, 1), False));
      Bad (Add_Fields (At_Date (1, 1, 1, 0, 0, 0), Only (7, 1), True));
      Bad (Add_Fields (0, Only (1, Int'Last), False));
      Bad (Add_Fields (0, Only (3, Int'First), False));
      Bad (Add_Fields (Int'Last, [others => 0], False));
   end Invalid_Inputs;

   overriding procedure Register_Tests (T : in out Arithmetic_Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Names'Access, "arithmetic from_name");
      Register_Routine (T, Sizes'Access, "arithmetic check_size");
      Register_Routine (T, Interrupts'Access, "arithmetic range_interrupts");
      Register_Routine (T, Adding'Access, "arithmetic add_fields edge cases");
      Register_Routine (T, Invalid_Inputs'Access, "arithmetic invalid inputs");
   end Register_Tests;

   overriding function Name (T : Arithmetic_Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("arithmetic");
   end Name;
end Test_Arithmetic;
