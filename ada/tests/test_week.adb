with Ada.Containers.Indefinite_Vectors;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;
with Ricemath_Datelogic.Calendar;
with Ricemath_Datelogic.Week;

package body Test_Week is
   use AUnit.Assertions;
   use Ricemath_Datelogic;
   use Ricemath_Datelogic.Calendar;
   use Ricemath_Datelogic.Week;
   use type Ada.Containers.Count_Type;

   package Cells is new Ada.Containers.Indefinite_Vectors (Positive, String);

   Replayed : Natural := 0;

   function Trim (S : String) return String is (Ada.Strings.Fixed.Trim (S, Ada.Strings.Both));

   function Split (Line : String; Sep : Character) return Cells.Vector is
      V     : Cells.Vector;
      First : Positive := Line'First;
   begin
      for I in Line'Range loop
         if Line (I) = Sep then
            V.Append (Trim (Line (First .. I - 1)));
            First := I + 1;
         end if;
      end loop;
      V.Append (Trim (Line (First .. Line'Last)));
      return V;
   end Split;

   --  The cells of a table row, without the empty cell before the first bar and after the last.
   function Row_Cells (Line : String) return Cells.Vector is
      V : constant Cells.Vector := Split (Trim (Line), '|');
      R : Cells.Vector;
   begin
      for I in V.First_Index + 1 .. V.Last_Index loop
         R.Append (V (I));
      end loop;
      if not R.Is_Empty and then R.Last_Element = "" then
         R.Delete_Last;
      end if;
      return R;
   end Row_Cells;

   procedure Open_Feature (F : in out Ada.Text_IO.File_Type; Path : String) is
   begin
      begin
         Ada.Text_IO.Open (F, Ada.Text_IO.In_File, "../spec/features/" & Path);
      exception
         when Ada.Text_IO.Name_Error =>
            Ada.Text_IO.Open (F, Ada.Text_IO.In_File, "../../spec/features/" & Path);
      end;
   end Open_Feature;

   --  All lines of a feature file that start with a bar, and the line "the ordered input years are".
   procedure Read (Path : String; Rows : out Cells.Vector; Years_Line : out Cells.Vector) is
      F : Ada.Text_IO.File_Type;
      Key : constant String := "the ordered input years are [";
   begin
      Open_Feature (F, Path);
      while not Ada.Text_IO.End_Of_File (F) loop
         declare
            L : constant String := Trim (Ada.Text_IO.Get_Line (F));
            P : constant Natural := Ada.Strings.Fixed.Index (L, Key);
         begin
            if L'Length > 2 and then L (L'First) = '|' then
               Rows.Append (L);
            elsif P > 0 then
               Years_Line := Split (L (P + Key'Length .. Ada.Strings.Fixed.Index (L, "]") - 1), ',');
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (F);
   end Read;

   function To_Int (S : String) return Int is (Int'Value (S));

   function Rules_Of (First, Rule : String) return Week_Rules is
      P : constant Rule_Result := Parse_Rule (Rule);
      M : constant Rules_Result := Make_Rules (To_Int (First), P.Value);
   begin
      Assert (P.Status.State = Ok and then M.Status.State = Ok, "rules " & First & " " & Rule);
      return M.Value;
   end Rules_Of;

   --  The number after a JSON key such as "year": in a text.
   function Num_After (S, Key : String) return Int is
      P : constant Natural := Ada.Strings.Fixed.Index (S, """" & Key & """:");
      First, Last : Natural;
   begin
      First := P + Key'Length + 3;
      Last := First;
      while Last < S'Last and then S (Last + 1) in '0' .. '9' | '-' loop
         Last := Last + 1;
      end loop;
      return Int'Value (S (First .. Last));
   end Num_After;

   procedure Check_Start (R : Week_Rules; Year : Int; Expect, Id : String) is
      S : constant Triple_Result := Week_Year_Start (R, Year);
   begin
      Assert (S.Status.State = Ok and then S.A = Num_After (Expect, "year") and then S.B = Num_After (Expect, "month")
              and then S.C = Num_After (Expect, "day"), Id);
      Replayed := Replayed + 1;
   end Check_Start;

   procedure Start_Rows (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Rows, Unused : Cells.Vector;
   begin
      Read ("week-year-starts/configured-starts.feature", Rows, Unused);
      for Line of Rows loop
         declare
            C : constant Cells.Vector := Row_Cells (Line);
         begin
            if C.Last_Index = 5 and then C (1) (1 .. 3) = "WYS" then
               Check_Start (Rules_Of (C (2), C (3)), To_Int (C (4)), C (5), C (1));
            end if;
         end;
      end loop;
      for Path of Split ("week-year-starts/endpoint-years.feature,week-year-starts/unusual-years.feature", ',') loop
         Rows.Clear;
         Read (Path, Rows, Unused);
         for Line of Rows loop
            declare
               C : constant Cells.Vector := Row_Cells (Line);
            begin
               --  Only an integer argument can be given to the Ada function; the other kinds are
               --  rejected by the argument type.
               if C.Last_Index = 3 and then C (1) (1 .. 3) = "WYS"
                 and then Ada.Strings.Fixed.Index (C (2), """kind"":""integer""") > 0
                 and then Ada.Strings.Fixed.Index (C (3), """year""") > 0
               then
                  Check_Start (Week_Rules'(Rule => (January, 4), others => <>), Num_After (C (2), "value"), C (3), C (1));
               end if;
            end;
         end loop;
      end loop;
   end Start_Rows;

   procedure Count_Rows (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Rows, Years : Cells.Vector;
      Done : Natural := 0;
   begin
      Read ("week-counts/week-counts.feature", Rows, Years);
      Assert (Years.Length = 14, "input years");
      for Line of Rows loop
         declare
            C : constant Cells.Vector := Row_Cells (Line);
         begin
            if C.Last_Index = 4 and then C (1) (1 .. 3) = "WC-" then
               declare
                  R      : constant Week_Rules := Rules_Of (C (2), C (3));
                  List   : constant String := C (4);
                  Counts : constant Cells.Vector := Split (List (List'First + 1 .. List'Last - 1), ',');
               begin
                  Assert (Counts.Length = Years.Length, C (1) & " count length");
                  for I in Years.First_Index .. Years.Last_Index loop
                     declare
                        W : constant Int_Result := Weeks_In_Year (R, To_Int (Years (I)));
                     begin
                        Assert (W.Status.State = Ok and then W.Value = To_Int (Counts (I)), C (1) & " year " & Years (I));
                     end;
                  end loop;
                  Done := Done + 1;
                  Replayed := Replayed + 1;
               end;
            end if;
         end;
      end loop;
      Assert (Done >= 100, "week count scenarios:" & Done'Image);
   end Count_Rows;

   procedure Edge_Cases (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      D : constant Week_Rules := (Rule => (January, 4), others => <>);
      Jan1  : constant Week_Rules := Rules_Of ("1", "jan1");
      Dow7  : constant Week_Rules := Rules_Of ("1", "DOW7");
      First : constant Week_Rules := Rules_Of ("3", "firstweekday");
   begin
      --  The same values as the Rust unit tests of src/week.rs.
      Assert (Week_Year_Start (D, 2024).A = 2024 and then Week_Year_Start (D, 2024).C = 1, "2024");
      Assert (Week_Year_Start (D, 2021).C = 4, "2021");
      Assert (Weeks_In_Year (D, 2020).Value = 53 and then Weeks_In_Year (D, 2021).Value = 52, "weeks");
      Assert (Week_Pair (D, 2040, 1, 1).A = 2039 and then Week_Pair (D, 2040, 1, 1).B = 52, "pair");
      Assert (Week_Start (D, 2040, 53).A = 2040 and then Week_Start (D, 2040, 53).B = 12
              and then Week_Start (D, 2040, 53).C = 31, "week 53 start");
      Assert (Week_Year_Start (Jan1, 2022) = (Success, 2021, 12, 27, True), "jan1");
      Assert (Week_Year_Start (Dow7, 2023) = (Success, 2022, 12, 26, True), "dow7");
      Assert (Week_Year_Start (First, 2023) = (Success, 2023, 1, 4, True), "firstweekday");
      Assert (Week_In_Calendar_Year (D, 2039, 1, 1).Value = 0 and then Week_In_Calendar_Year (D, 2040, 12, 31).Value = 53,
              "calendar year week numbers");
      Assert (Parse_Rule ("JAN4").Value = (January, 4) and then Parse_Rule ("dow7").Value = (Weekday_Of_January, 7),
              "rule names");
      Assert (With_First_Weekday (D, 7).Value.First_Weekday = 7, "with first weekday");
   end Edge_Cases;

   type Int_List is array (Positive range <>) of Int;
   Years_Bad : constant Int_List := [Int'First, Int'Last, 2_000_000_000, -2_000_000_000];
   Weeks_Bad : constant Int_List := [Int'First, -1, 0, 54, Int'Last];

   --  One invalid input for each function: a failed result with the error kind, no exception.
   procedure Invalid_Inputs (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      D : constant Week_Rules := (Rule => (January, 4), others => <>);
      procedure Bad (R : Result; Kind : String) is
      begin
         Assert (R.State = Failed and then Reason_Text (R) = Kind and then Argument_Name (R)'Length > 0, Kind);
      end Bad;
   begin
      for Text of Split ("|jan0|jan8|dow0|dow8|jan10|first-day|jan", '|') loop
         Bad (Parse_Rule (Text).Status, "SetUnknownOption");
      end loop;
      Bad (Make_Rules (0, (January, 4)).Status, "SetUnknownOption");
      Bad (Make_Rules (8, (January, 4)).Status, "SetUnknownOption");
      Bad (With_First_Weekday (D, Int'Last).Status, "SetUnknownOption");
      for Year of Years_Bad loop
         Bad (Week_Year_Start_Number (D, Year).Status, "SetInvalidDate");
         Bad (Week_Year_Start (D, Year).Status, "SetInvalidDate");
         Bad (Weeks_In_Year (D, Year).Status, "SetInvalidDate");
      end loop;
      Bad (Week_Pair (D, 2040, 2, 30).Status, "SetInvalidDate");
      Bad (Week_Pair (D, Int'Last, 1, 1).Status, "SetInvalidDate");
      Bad (Week_In_Calendar_Year (D, Int'First, 1, 1).Status, "SetInvalidDate");
      for Week of Weeks_Bad loop
         Bad (Week_Start (D, 2040, Week).Status, "SetInvalidArguments");
      end loop;
      Bad (Week_Start (D, 2039, 54).Status, "SetInvalidArguments");
      Bad (Week_Start (D, Int'Last, 1).Status, "SetInvalidDate");
   end Invalid_Inputs;

   procedure Replay_Count (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (Replayed >= 100, "week scenarios replayed:" & Replayed'Image);
   end Replay_Count;

   overriding procedure Register_Tests (T : in out Week_Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Start_Rows'Access, "scenarios: week-year starts");
      Register_Routine (T, Count_Rows'Access, "scenarios: week counts");
      Register_Routine (T, Replay_Count'Access, "week scenario count");
      Register_Routine (T, Edge_Cases'Access, "week edge cases");
      Register_Routine (T, Invalid_Inputs'Access, "week invalid inputs");
   end Register_Tests;

   overriding function Name (T : Week_Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("week");
   end Name;
end Test_Week;
