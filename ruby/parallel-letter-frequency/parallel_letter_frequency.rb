=begin
Write your code for the 'Parallel Letter Frequency' exercise in this file. Make
the tests in `parallel_letter_frequency_test.rb` pass.

To get started with TDD, see the `README.md` file in your
`ruby/parallel_letter_frequency` directory.
=end

module ParallelLetterFrequency
  extend self

  def count(texts)
    texts.map(&method(:word_counting_ractor)).lazy.reduce({},&method(:merge_results))
  end

  def merge_results(acc, ractor)
    count2 = ractor.value
    acc.merge!(count2) do |_key, val1, val2|
      (val1 || 0) + (val2 || 0)
    end
  end

  def word_counting_ractor(str)
    Ractor.new(str) do |str|
      str.downcase
         .strip
         .gsub(/[[:punct:]0-9\s]/,"")
         .each_grapheme_cluster
         .each_with_object({}) do |char, acc|
        if acc[char]
          acc[char] = acc[char] + 1
        else
          acc[char] = 1
        end
      end
    end
  end
end
