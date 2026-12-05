/*
 * Name: <your name>
 * CSCI 4342 - Research Paper: Number Analysis (Reference Solution)
 *
 * Reads the integers in the input file, one per line, sorts them
 * into ascending order with a merge sort, computes the six
 * statistics the Research Paper assignment asks for -- minimum,
 * maximum, mean, median, mode and population standard deviation --
 * and writes the sorted values followed by the labeled statistics
 * to the output file, in the format given under "The program".
 * The time taken by the sort and the statistics alone, without the
 * file reading and writing, is measured with `System.nanoTime` and
 * printed on the console, as "What to measure" asks.  Written for
 * JDK 21.
 *
 * Files required to run this program: csci4342_NumberAnalysis.java
 * only.
 *
 * Example (JDK 21):
 *   javac csci4342_NumberAnalysis.java
 *   java csci4342_NumberAnalysis numbers.txt output.txt
 */





// Reading the input file and writing the output file.
import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;


// The labeled statistic lines, shared by the console and the file.
import java.util.List;


// Formatting the real-valued statistics with a '.' decimal point.
import java.util.Locale;





/*
 * The class is named after its file, in the style of the course's
 * other reference solutions (`csci4342_Part1`, `csci4342_Part2`,
 * ...), which is why it starts in lower case.
 */
public class csci4342_NumberAnalysis {
    /**
     * Reads the integers, sorts them, computes the statistics, writes
     * the output file, and reports the statistics and the computation
     * time on the console.  Any error on the way is a `StopError`,
     * caught here: its message is printed and the program exits with
     * status 1.
     */
    public static void main(String[] args) {
        if(args.length != 2) {
            System.out.println("Usage: java csci4342_NumberAnalysis"
                    + " <input file> <output file>");
            System.exit(1);
        }


        /*
         * Only the sort and the statistics are timed, as "What to
         * measure" asks: the reading before them and the writing
         * after them are left out.
         */
        try {
            int[] values = readIntegers(Path.of(args[0]));
            long start = System.nanoTime();
            mergeSort(values);
            Statistics statistics = computeStatistics(values);
            long nanoseconds = System.nanoTime() - start;
            writeOutput(Path.of(args[1]), values, statistics);
            report(statistics, nanoseconds, args[1]);
        }

        catch(StopError e) {
            System.out.println(e.getMessage());
            System.exit(1);
        }
    }	// end of the method "main"





    /*
     * ===============================================================
     * Reading the input
     * ===============================================================
     */


    /**
     * Reads the integers in the file at `path`, one per line, into an
     * array, in the order they appear.  Each line is stripped of
     * surrounding white space before it is parsed, so a Windows line
     * ending or a stray space is harmless; a line that is still not
     * an integer stops the program, as does an empty file, since its
     * statistics would be undefined.
     */
    private static int[] readIntegers(Path path) {
        List<String> lines;


        try {
            lines = Files.readAllLines(path);
        }

        catch(IOException e) {
            throw new StopError("Cannot read " + path + ": " + e);
        }


        if(lines.isEmpty()) {
            throw new StopError("The input file " + path
                    + " is empty; there is nothing to analyze");
        }


        int[] values = new int[lines.size()];


        for(int i = 0; i < values.length; i++) {
            try {
                values[i] = Integer.parseInt(lines.get(i).strip());
            }

            catch(NumberFormatException e) {
                throw new StopError("Line " + (i + 1) + " of " + path
                        + " is not an integer: '" + lines.get(i)
                        + "'");
            }
        }


        return values;
    }	// end of the method "readIntegers"





    /*
     * ===============================================================
     * Sorting
     * ===============================================================
     *
     * The sort is a top-down merge sort, written out in full because
     * the assignment forbids a library sort (`Arrays.sort` here).  It
     * was chosen for three reasons.  It runs in O(n log n) time in
     * every case, so 100,000 values cost about 1.7 million
     * comparisons rather than the five billion or so of a quadratic
     * sort -- the difference, in a slow implementation, between a
     * fraction of a second and minutes.  It is stable.  And it needs
     * nothing but arrays and recursion, so the same algorithm ports
     * to any language a team might choose, which is what the
     * assignment requires of the two implementations.
     */


    /**
     * Sorts `values` into ascending order, in place.  The scratch
     * array the merges need is allocated once, here, rather than
     * once per merge.
     */
    private static void mergeSort(int[] values) {
        int[] scratch = new int[values.length];
        sortRange(values, scratch, 0, values.length);
    }	// end of the method "mergeSort"





    /**
     * Sorts the half-open range `values[low .. high)`: splits it in
     * the middle, sorts each half recursively, and merges the two
     * sorted halves.  A range of fewer than two elements is already
     * sorted, which is what ends the recursion.
     */
    private static void sortRange(int[] values, int[] scratch,
            int low, int high) {
        if(high - low < 2) {
            return;
        }


        int middle = low + (high - low) / 2;
        sortRange(values, scratch, low, middle);
        sortRange(values, scratch, middle, high);
        merge(values, scratch, low, middle, high);
    }	// end of the method "sortRange"





    /**
     * Merges the two adjacent sorted ranges `values[low .. middle)`
     * and `values[middle .. high)` into the single sorted range
     * `values[low .. high)`.  The merged sequence is built in
     * `scratch` and then copied back.  When the heads of the two
     * ranges are equal, the one from the left range goes first,
     * which is what keeps the sort stable.
     */
    private static void merge(int[] values, int[] scratch, int low,
            int middle, int high) {
        int i = low;       // next element of the left range
        int j = middle;    // next element of the right range
        int k = low;       // next free slot in `scratch`


        while(i < middle && j < high) {
            if(values[i] <= values[j]) {
                scratch[k++] = values[i++];
            }

            else {
                scratch[k++] = values[j++];
            }
        }


        // What is left of either range is already in order.
        while(i < middle) {
            scratch[k++] = values[i++];
        }


        while(j < high) {
            scratch[k++] = values[j++];
        }


        /*
         * Copying is not sorting, so `System.arraycopy` is within the
         * rules; a `for` loop would do the same job.
         */
        System.arraycopy(scratch, low, values, low, high - low);
    }	// end of the method "merge"





    /*
     * ===============================================================
     * Statistics
     * ===============================================================
     *
     * The definitions are the assignment's, so that every team
     * computes the same thing: the median of an even number of values
     * is the mean of the two middle ones; the mode is the most
     * frequent value, the smallest of them if several tie; and the
     * standard deviation is the population standard deviation, which
     * divides by n rather than n - 1.  Every statistic is computed
     * here, by hand -- the assignment rules out `IntStream.min`,
     * `summaryStatistics` and their relatives.
     */


    /**
     * The six statistics the assignment asks for.  The minimum,
     * maximum and mode are integers; the mean, median and standard
     * deviation are real numbers, reported to four decimal places.
     */
    private record Statistics(int minimum, int maximum, double mean,
            double median, int mode, double standardDeviation) {
        /**
         * The six statistics as the labeled lines of the output
         * format, in the order the assignment prescribes.
         */
        private List<String> labeledLines() {
            return List.of("minimum: " + minimum,
                    "maximum: " + maximum,
                    "mean: " + rounded(mean),
                    "median: " + rounded(median),
                    "mode: " + mode,
                    "standard deviation: "
                            + rounded(standardDeviation));
        }	// end of the method "labeledLines"
    }	// end of Record "Statistics"





    /**
     * Computes the six statistics of `values`, which must already be
     * sorted in ascending order: the minimum and the maximum are then
     * its first and last elements, the median sits in its middle, and
     * equal values are adjacent, which is what lets a single pass
     * find the mode.
     */
    private static Statistics computeStatistics(int[] values) {
        int n = values.length;
        int minimum = values[0];
        int maximum = values[n - 1];
        double mean = (double) sumOf(values) / n;
        double median = medianOf(values);
        int mode = modeOf(values);
        double standardDeviation = standardDeviationOf(values, mean);
        return new Statistics(minimum, maximum, mean, median, mode,
                standardDeviation);
    }	// end of the method "computeStatistics"





    /**
     * The sum of `values`, as a `long`: the sum of 100,000 `int`s can
     * overflow an `int`, but it is far inside the range of a `long`.
     */
    private static long sumOf(int[] values) {
        long sum = 0;


        for(int value : values) {
            sum += value;
        }


        return sum;
    }	// end of the method "sumOf"





    /**
     * The median of `values`, which must be sorted: the middle value
     * when there are an odd number of them, and the mean of the two
     * middle values when there are an even number.
     */
    private static double medianOf(int[] values) {
        int n = values.length;


        if(n % 2 == 1) {
            return values[n / 2];
        }


        /*
         * The cast makes the addition a `double` one, so that two
         * middle values near the top of the `int` range cannot
         * overflow; the result is still exact, since the sum of two
         * `int`s fits in the 53 bits of a `double`'s significand.
         */
        return ((double) values[n / 2 - 1] + values[n / 2]) / 2;
    }	// end of the method "medianOf"





    /**
     * The mode of `values`, which must be sorted: the value that
     * occurs most often, and the smallest such value if several tie.
     * In a sorted array equal values form runs, so one pass that
     * measures each run finds the mode.  A run displaces the best so
     * far only when it is strictly longer, and the runs are met in
     * ascending order, so a tie goes to the smallest value.
     */
    private static int modeOf(int[] values) {
        int mode = values[0];
        int modeCount = 0;
        int runCount = 0;


        for(int i = 0; i < values.length; i++) {
            if(i > 0 && values[i] == values[i - 1]) {
                runCount++;
            }

            else {
                runCount = 1;
            }


            if(runCount > modeCount) {
                mode = values[i];
                modeCount = runCount;
            }
        }


        return mode;
    }	// end of the method "modeOf"





    /**
     * The population standard deviation of `values` about `mean`: the
     * square root of the mean of the squared deviations, dividing by
     * n and not by n - 1.  The deviations are taken from a mean
     * computed beforehand -- two passes over the data -- because the
     * one-pass "mean of the squares minus the square of the mean"
     * form loses precision through cancellation when the values are
     * large compared with their spread.
     */
    private static double standardDeviationOf(int[] values,
            double mean) {
        double sumOfSquares = 0;


        for(int value : values) {
            double deviation = value - mean;
            sumOfSquares += deviation * deviation;
        }


        return Math.sqrt(sumOfSquares / values.length);
    }	// end of the method "standardDeviationOf"





    /**
     * Formats `x` to four decimal places, rounded.  `%.4f` rounds
     * half up on the exact decimal value of the `double`, which is
     * what the assignment means by "rounded rather than truncated".
     * `Locale.ROOT` fixes the decimal point as '.', so that the
     * output keeps to the required format on a machine whose default
     * locale writes decimals with a comma.
     */
    private static String rounded(double x) {
        return String.format(Locale.ROOT, "%.4f", x);
    }	// end of the method "rounded"





    /*
     * ===============================================================
     * Writing the output
     * ===============================================================
     */


    /**
     * Writes the sorted values, one per line, followed by the six
     * labeled statistics, to the file at `path`, in the format given
     * under "The program" -- so that this output and a team's can be
     * compared with a single `diff`.  Lines end with '\n' on every
     * platform, for the same reason.
     */
    private static void writeOutput(Path path, int[] values,
            Statistics statistics) {
        StringBuilder text = new StringBuilder();


        for(int value : values) {
            text.append(value).append('\n');
        }


        for(String line : statistics.labeledLines()) {
            text.append(line).append('\n');
        }


        try {
            Files.writeString(path, text);
        }

        catch(IOException e) {
            throw new StopError("Cannot write " + path + ": " + e);
        }
    }	// end of the method "writeOutput"





    /**
     * Prints the six statistics and the computation time on the
     * console, so that a run shows its result without the output file
     * being opened.  The time covers the sort and the statistics
     * only, as "What to measure" asks, and is given in milliseconds
     * to three decimal places.
     */
    private static void report(Statistics statistics,
            long nanoseconds, String outputFile) {
        for(String line : statistics.labeledLines()) {
            System.out.println(line);
        }


        double milliseconds = nanoseconds / 1e6;
        System.out.println("computation time (sort and statistics): "
                + String.format(Locale.ROOT, "%.3f", milliseconds)
                + " ms");
        System.out.println("sorted values and statistics written to "
                + outputFile);
    }	// end of the method "report"





    /*
     * ===============================================================
     * Stopping on an error
     * ===============================================================
     */


    /**
     * Thrown wherever the program must stop -- an unreadable input
     * file, a line that is not an integer, an unwritable output file
     * -- and caught once, in `main`, which prints the message and
     * exits with status 1.  Throwing, rather than calling
     * `System.exit` on the spot, lets the compiler see that control
     * does not continue past the error.
     */
    private static final class StopError extends RuntimeException {
        /**
         * Creates the error with the message `main` will print.
         */
        private StopError(String message) {
            super(message);
        }	// end of the constructor "StopError"
    }		// end of Class "StopError"
}			// end of Class "csci4342_NumberAnalysis"
