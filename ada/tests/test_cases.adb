with Ada.Calendar;
with AUnit.Assertions;
with Ricemath_Datelogic;
with Ricemath_Datelogic.Tables;

package body Test_Cases is
   use AUnit.Assertions;
   use Ricemath_Datelogic;

   procedure Result_Record (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      R : constant Result := Failure ("month", "out of range");
   begin
      Assert (R.State = Failed, "status");
      Assert (Argument_Name (R) = "month", "argument");
      Assert (Reason_Text (R) = "out of range", "reason");
   end Result_Record;

   procedure Bad_Input_No_Exception (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Time : Ada.Calendar.Time;
      R    : Result;
   begin
      To_Calendar ((Month => 13, others => <>), Time, R);
      Assert (R.State = Failed and then Argument_Name (R) = "month", "month 13");
      To_Calendar ((Month => 2, Day => 30, others => <>), Time, R);
      Assert (R.State = Failed, "30 February");
   end Bad_Input_No_Exception;

   procedure Round_Trip (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Samples : constant array (1 .. 5) of Date_Time :=
        [(1901, 1, 1, 0, 0, 0, 0), (1970, 1, 1, 0, 0, 0, 0), (2000, 2, 29, 23, 59, 59, 999_999_999),
         (2024, 12, 31, 12, 30, 15, 500_000_000), (2099, 12, 31, 23, 59, 59, 0)];
   begin
      for D of Samples loop
         declare
            Time : Ada.Calendar.Time;
            R    : Result;
         begin
            To_Calendar (D, Time, R);
            Assert (R.State = Ok, "convert");
            Assert (To_Date_Time (Time) = D, "round trip");
            declare
               Back : Ada.Calendar.Time;
            begin
               To_Calendar (To_Date_Time (Time), Back, R);
               Assert (Ada.Calendar."=" (Back, Time), "time round trip");
            end;
         end;
      end loop;
   end Round_Trip;

   procedure Present_Argument (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Time : Ada.Calendar.Time;
      R    : Result;
   begin
      To_Calendar ((2020, 5, 6, 7, 8, 9, 0), Time, R);
      Assert (Present (Time) = (2020, 5, 6, 7, 8, 9, 0), "given time");
      Assert (Present.Year >= 2020, "system clock");
   end Present_Argument;

   procedure Tables_Filled (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use Ricemath_Datelogic.Tables;
   begin
      for I in 1 .. Language_Count loop
         Assert (Language_Name (I)'Length > 0 and then Month_Name (I, 12)'Length > 0
                 and then Weekday_Name (I, 7)'Length > 0, "language entry");
      end loop;
      Assert (Language_Name (Language_Count) = "turkish", "last language");
      Assert (Zone_Name (1)'Length > 0 and then Link_Target (Link_Count)'Length > 0, "zones");
      Assert (Month_Name (1, 1) = "January", "english month");
      Assert (Zone_Name (Zone_Count)'Length > 0, "zone name");
      Assert (Link_Alias (1) = "Africa/Accra" and then Link_Target (1) = "Africa/Abidjan", "link");
   end Tables_Filled;

   overriding procedure Register_Tests (T : in out Datelogic_Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Result_Record'Access, "result record holds status, argument, reason");
      Register_Routine (T, Bad_Input_No_Exception'Access, "bad input gives a result, no exception");
      Register_Routine (T, Round_Trip'Access, "Calendar round trip");
      Register_Routine (T, Present_Argument'Access, "present time is an argument or the clock");
      Register_Routine (T, Tables_Filled'Access, "generated tables");
   end Register_Tests;

   overriding function Name (T : Datelogic_Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("datelogic");
   end Name;
end Test_Cases;
