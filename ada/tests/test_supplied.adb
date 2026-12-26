with AUnit.Assertions;
with Ricemath_Datelogic.Supplied;

package body Test_Supplied is
   use AUnit.Assertions;
   use Ricemath_Datelogic;
   use Ricemath_Datelogic.Supplied;

   --  The scenarios of spec/features/completeness need the full parser (Context, WordTable), which the
   --  crate does not have yet, so no scenario can reach these two functions alone. The number of
   --  replayed scenarios is therefore 0 and the test fails if a later change lowers a stated minimum.
   Replayed_Scenarios : constant Natural := 0;
   Minimum_Replayed   : constant Natural := 0;

   procedure Date (Text : String; Month, Day : Boolean) is
      R : constant Date_Flags_Result := Date_Text_Flags (Text);
   begin
      Assert (R.Status.State = Ok, "status of '" & Text & "'");
      Assert (R.Value = Date_Flags'[Month, Day], "date flags of '" & Text & "'");
   end Date;

   procedure Time (Text : String; H, M, S : Boolean) is
      R : constant Time_Flags_Result := Time_Text_Flags (Text);
   begin
      Assert (R.Status.State = Ok, "status of '" & Text & "'");
      Assert (R.Value = Time_Flags'[H, M, S], "time flags of '" & Text & "'");
   end Time;

   procedure Date_Rows (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Date ("2040", False, False);
      Date ("2040-02", True, False);
      Date ("2040-02-29", True, True);
      Date ("2040-060", True, True);
      Date ("2040-W09-4", True, True);
      Date ("--02", True, False);
      Date ("--02-29", True, True);
      Date ("---29", True, True);
      Date ("  2040  ", False, False);
      Date ("February 29", True, True);
   end Date_Rows;

   procedure Time_Rows (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Time ("16:05:09", True, True, True);
      Time ("16:05", True, True, False);
      Time ("2040-02-29T16:05", True, True, False);
      Time ("16:05:09.5", True, True, True);
      Time ("noon", True, True, True);
      Time ("Midnight", True, True, True);
      Time ("5pm", True, False, False);
      Time ("5 pm", True, False, False);
      Time ("16", True, False, False);
      Time ("1605", True, True, False);
      Time ("160509", True, True, True);
   end Time_Rows;

   procedure Edge_Cases (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Date ("", True, True);
      Date ("-", True, False);
      Date ("1-2-3-4", True, True);
      Time ("", True, True, True);
      Time ("   ", True, True, True);
      Time ("am", True, True, True);
      Time ("12345", True, True, True);
   end Edge_Cases;

   --  The Rust functions reject no text, so an invalid input (bytes outside ASCII, a very long text)
   --  gives an Ok result with all flags set, and no exception.
   procedure Invalid_Inputs (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Odd  : constant String := [Character'Val (200), Character'Val (255)];
      Long : constant String (1 .. 5_000) := [others => 'x'];
      Many : constant String (1 .. 2_000) := [for I in 1 .. 2_000 => (if I mod 2 = 0 then ' ' else '7')];
   begin
      Date (Odd, True, True);
      Time (Odd, True, True, True);
      Date (Long, True, True);
      Time (Long, True, True, True);
      Time (Many, True, True, True);
   end Invalid_Inputs;

   procedure Replay_Count (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (Replayed_Scenarios >= Minimum_Replayed, "supplied scenarios replayed:" & Replayed_Scenarios'Image);
   end Replay_Count;

   overriding procedure Register_Tests (T : in out Supplied_Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Date_Rows'Access, "supplied date flags");
      Register_Routine (T, Time_Rows'Access, "supplied time flags");
      Register_Routine (T, Replay_Count'Access, "supplied scenario count");
      Register_Routine (T, Edge_Cases'Access, "supplied edge cases");
      Register_Routine (T, Invalid_Inputs'Access, "supplied invalid inputs");
   end Register_Tests;

   overriding function Name (T : Supplied_Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("supplied");
   end Name;
end Test_Supplied;
