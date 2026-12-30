//! The `italian_yaml` format is defined by [`cms`](https://cms.readthedocs.io/en/v1.4/External%20contest%20formats.html#italian-import-format)
//! and it's the most used format in the Italian Olympiads.
//!
//! # `gen/GEN` format
//! Here it's provided the definition of the format of the `gen/GEN` file, as interpreted by
//! task-maker. The aim is to be as compatible as possible to the format accepted by `cmsMake` and
//! `cmsImportTask`.
//!
//! The `gen/GEN` file describes how the input files of the testcases should be generated and how
//! the subtasks are composed. The formal definition of the format can be found looking at the
//! [parsing grammar](https://github.com/olimpiadi-informatica/task-maker-rust/blob/master/task-maker-format/src/ioi/format/italian_yaml/GEN.pest).
//! The format is described here informally.
//!
//! Each line of that file can be of one of the following types:
//!
//! - if the line starts with `# ` (number sign followed by a space) it is a comment and will be
//!   ignored. Example: `# this is a comment`
//! - if the line starts with `#ST:` it is the marker of the start of a new subtask. Following the
//!   column there is the score of the subtask, an integer number. Example: `#ST: 20`, meaning that
//!   all the following testcases, before the next `#ST:` are grouped in a single subtask worth 20
//!   points.
//! - if the line starts with `#COPY:` it is a testcase with a static input file, meaning that the
//!   input file will be simply copied from the path specified after the column. Example:
//!   `#COPY: gen/hardcoded.in`. The path is relative to the task root directory and the file must
//!   exists and be readable from task-maker. The path should not contain spaces.
//! - non-empty lines not starting with `#` defines a new testcases each. Each line contains
//!   command line arguments to pass to the generator executable. The generator should be named
//!   `gen/generator.*` or `gen/generatore.*`. Example: `1 2 3`, the generator will be invoked
//!   passing the three arguments.
//!
//! If a line contains a `#`, all the characters following it (`#` included) will be ignored as they
//! are considered comments. Example: `1 2 3 # inline comment`.
//!
//! If no `#ST` lines are present, a single subtask worth 100 points is automatically added.
//!
//! ## Full example of `gen/GEN`
//!
//! ```text
//! # N     M       seed
//! #ST: 0
//! #COPY: gen/example1.txt
//! #COPY: gen/example2.txt
//!
//! #ST: 30
//! 10      1000    101
//! 20      1000    102
//! 1       1       103 # corner case!
//!
//! #ST: 70
//! 1000    10000   201
//! 2000    10000   202
//! ```
//!
//! In this example the first line is ignored since it's a comment, then the definition of a subtask
//! of zero points starts. The content of that subtask are 2 hardcoded input files, for example the
//! sample cases in the text statement.
//!
//! Then a new subtask of 30 points starts, it's composed of 3 testcases. Note that the comment on
//! the third will be ignored and just the 3 numbers will be passed to the generator.
//!
//! Then there is a third subtask with 2 testcases.
//!
//! # `gen/cases.gen` format
//!
//! The `gen/GEN` format is pretty limited regarding some important aspects of task preparation. For
//! example it allows you to use just a single generator and a single validator. A new format, not
//! yet officially supported by `cms` (but workaround exists!), is here described.
//!
//! The formal definition of the format can be found in the
//! [parsing grammar](https://github.com/olimpiadi-informatica/task-maker-rust/blob/master/task-maker-format/src/ioi/format/italian_yaml/cases.gen.pest).
//! An informal explanation is here provided.
//!
//! Similarly to `gen/GEN`, each line is independent and can be one of the following:
//! - if it starts with `#` it is a comment and will be ignored.
//! - if it starts with `:` it is a command and what follows is described below.
//! - otherwise if it does not start with `#` nor `:`, it's a simple testcase definition. The
//!   testcases will be generated using the _current generator_, which is either the default one or
//!   the overridden one in the current subtask.
//!
//! If a line contains a `#`, all the characters following it (`#` included) will be ignored as they
//! are considered comments. Example: `1 2 3 # inline comment`.
//!
//! ## Backwards compatibility with cms
//! Since the importers of cms do not yet support the `cases.gen` format, there is a workaround that
//! works as follows: when the task is built task-maker will create a _fake_ `gen/GEN` with just the
//! metadata needed by `cmsImportTask` (like the number of testcases and subtasks).
//!
//! This file also contains some comments that may be found useful for debugging the generations.
//!
//! That file will be ignore by task-maker if the `cases.gen` file is present and will be removed
//! with `--clean`. Note that you should not edit that file because it will be overwritten the next
//! time task-maker will be launched. To keep that file you should remove the comment containing
//! `tm-allow-delete`.
//!
//! ## `cases.gen` commands
//! The lines starting with a column `:` are commands. What follows the column is the actual command
//! which can be of many types.
//!
//! ### `: GEN name path [args...]`
//! This command registers a new generator for the task. The generator is referenced in the file
//! with the specified `name`, a unique string without spaces. That generator's source file will be
//! found at the specified `path`. The optional following `args...` define the command line
//! arguments of this generator, they will be used for validating the constraints (see below).
//!
//! If the name is `default` the generator will be considered the default one and will be used when
//! no specific generator is selected.
//!
//! Example: `: GEN default gen/generator.py N M seed` defines the _default_ generator for the task,
//! whose source file is at `gen/generator.py` (relative to the task's root directory) and will
//! accept 3 arguments named `N`, `M` and `seed`. When this generator will be used the variables
//! `$N`, `$M` and `$seed` will be set and available for the constraint evaluation.
//!
//! Example: `: GEN line gen/line.py` defines a new generator named `line` whose parameters are not
//! known and won't be validated.
//!
//! ### `: VAL name path [args...]`
//! This command registers a new validator for the task. The semantics of the command are the same
//! of `: GEN name path [args...]`, including the behaviour of the `default` name.
//!
//! If no arguments are specified for the validator the default behaviour is to pass the variables
//! `$INPUT` and `$ST_NUM` (similar to `gen/GEN`, but the subtask is 0-based).
//!
//! Note that, differently than `: GEN` the arguments of the validator do not define new variables,
//! instead defines which parameters task-maker will pass to the validator. Because of that the
//! variables should be prefixed with `$` (the variables are used, not declared).
//!
//! Note that the `name` must be unique among the validators, but it can be the same of the one of
//! a generator.
//!
//! Example: `: VAL default gen/validator.py` defines the _default_ validator for the task.
//!
//! Example: `: VAL line gen/val_line.py $INPUT $ST_NUM` defines the `line` validator which takes 2
//! arguments, the same as the default behaviour, but using the variables to specify them.
//!
//! ### `: GEN name`
//! This command overrides the default generator for the current subtask, meaning that all the
//! testcases in the current subtask, following this command, will use the generator named `name` by
//! default. A generator named `name` must have been previously defined.
//!
//! Example: `: GEN line` sets the current generator to `line`.
//!
//! ### `: VAL name`
//! This command overrides the default validator for the current subtask, meaning that all the
//! testcases in the current subtask, following this command, will use the validator named `name`.
//! A validator named `name` must have been previously defined.
//!
//! Example: `: VAL line` sets the current validator to `line`.
//!
//! ### `: CONSTRAINT operand (operator operand)+`
//! This command adds a constraint that validates the parameters of the testcases. The arguments of
//! `: CONSTRAINT` form an expression that is an inequality (with equalities allowed) between
//! constants and variables. When a testcase is defined using a generator with the arguments known,
//! all those variables become defined and will be checked with all the constraints.
//!
//! The operators available are: < <= > >= =, but note that the inequalities must have the same
//! direction (cannot mix < and >).
//!
//! Constraints defined before the first subtask will be used for all the subtasks. Constraints
//! defined inside a subtask will be used only for that subtask.
//!
//! Example: `:CONSTRAINT 0 <= $N < $M <= 1000000` will check that the variables `$N` and `$M` are
//! between 0 and 1000000 and `$N` is smaller than `$M`.
//!
//! ### `: SUBTASK score [name]`
//! This command marks the start of a new subtask, just like how `#ST` in `gen/GEN` did. The score
//! can be a simple floating point number (either an integer or an integer.integer). The name
//! that follows is optional and will be included in the subtask metadata.
//!
//! When a new subtask is started the generator and validator will be reset to the default ones.
//!
//! Example: `: SUBTASK 40 all-the-nodes-are-in-a-line` defines a new subtask worth 40 points, with
//! the provided name.
//!
//! ### `: COPY path`
//! This command creates a new testcase coping the input file from the specified path, relative to
//! the task root directory. The file will be validated using the current validator of the subtask.
//!
//! Example: `: COPY gen/hardcoded.in`
//!
//! ### `: RUN name args...`
//! This command creates a new testcase using the generator named `name`, passing to it the
//! following arguments. The generator must have been previously defined.
//!
//! If the generator has the definition of its parameters, they will be used for assigning the
//! variables for checking the constraints. All the constraints must be satisfied for each testcase.
//!
//! The arguments provided are parsed with a shell lexer, meaning that `"` and `'` have a semantic
//! value (the same as a shell). Unlike `gen/GEN` you can pass arguments with a space in it using
//! the quotes.
//!
//! Example: `: RUN line 1 2 3` will run the `line` generator passing the three integers as
//! arguments.
//!
//! ## Testcase definition
//! Similarly to `gen/GEN` lines that are not commands nor comments are simple testcase definition.
//! Their semantics is the same of `: RUN default args...`.
//!
//! ## Automatic variables
//! In the constraint evaluation and in the validator argument specification all the variables
//! obtained from the parsing of the generator's arguments will be available. Also some automatic
//! variables will be available:
//! - `$ST_NUM`: the 0-based index of the subtask
//! - `$ST_NAME`: the name of the subtask
//! - `$INPUT` _(only for validators)_: the name of the file to validate
//!
//! ## Full example of `cases.gen`
//! ```text
//! : GEN default gen/generator.py N M seed
//! : GEN line gen/line.py N seed
//! : GEN hard gen/hard.py
//!
//! : VAL default gen/validator.py
//! : VAL line gen/val_line.py $INPUT $ST_NUM # same as default
//!
//! : CONSTRAINT 1 <= $N <= 1000
//! : CONSTRAINT 1 <= $M <= 1000000
//!
//! : SUBTASK 0 examples
//! : COPY gen/example1.in
//! : COPY gen/example2.in
//!
//! : SUBTASK 30 nodes-are-in-a-line
//! : GEN line
//! : VAL line
//! : CONSTRAINT $N <= 500
//! 500   101
//! 500   102
//!
//! : SUBTASK 70
//! 1000   1000      201
//! 1000   1000000   202
//! : RUN hard 1000 1000 95% 12.3 203
//! ```
//!
//! In this example 3 generators and 2 validators are defined, named `default`, `line`, `hard` and
//! `default`, `line` respectively. The `default` and `line` generators have their parameters
//! specified, they will be used for the constraints check; the `hard` generator arguments won't be
//! validated.
//!
//! Note that the second validator has the arguments specified, and they are the same as the default
//! ones. Also note that the inline comment will be ignored.
//!
//! This file defines 3 subtasks, worth 0, 30 and 70 points each.
//!
//! The first subtask contains 2 testcases whose file will be simply copied from the specified
//! paths.
//!
//! The second subtask has 2 testcases each generated with the `line` generator and validated with
//! the `line` validator. Note that there is an additional constraint for the subtask, it will be
//! checked only in this subtask.
//!
//! The third subtask will use the `default` generator and validator, except for the last testcase
//! which will use the `hard` one. Note that since the `hard` generator does not have the argument
//! specification, its parameters won't be checked. Also note that the constraint `$N <= 500` won't
//! be checked because it was scoped only to the second subtask.
//! The subtask also does not have a name, the default one (`subtask2`) will be used.

use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use anyhow::{anyhow, bail, Context, Error};
use itertools::Itertools;
use serde::{Deserialize, Serialize, Serializer};
use task_maker_lang::GraderMap;
use unic::normal::StrNormalForm;
use unic::ucd::category::GeneralCategory;

use crate::ioi::sanity_checks::get_sanity_checks;
use crate::ioi::{
    make_task_booklets, BatchTypeData, Checker, CommunicationTypeData, IOITask, InputValidator,
    InputValidatorGenerator, InteractiveTypeData, OutputGenerator, SubtaskId, SubtaskInfo,
    TaskType, TestcaseId, TestcaseInfo, TestcaseScoreAggregator, UserIo, TM_VALIDATION_FILE_NAME,
};
use crate::{find_source_file, list_files, EvaluationConfig, WriteBinTo};

mod cases_gen;
mod gen_gen;
mod static_inputs;

/// String placed in the auto-generated files marking them as safely deletable.
pub(crate) const TM_ALLOW_DELETE_COOKIE: &str = "tm-allow-delete";

/// The set of valid Unicode General Categories for the characters composing a subtask name.
pub const VALID_SUBTASK_NAME_CHARACTER_CATEGORIES: &[GeneralCategory] = &[
    // L group (included in XID_Start)
    GeneralCategory::LowercaseLetter,
    GeneralCategory::ModifierLetter,
    GeneralCategory::OtherLetter,
    GeneralCategory::TitlecaseLetter,
    GeneralCategory::UppercaseLetter,
    // Nd group (included in XID_Continue)
    GeneralCategory::DecimalNumber,
    // Nl group (included in XID_Start)
    GeneralCategory::LetterNumber,
    // Mc group (included in XID_Continue)
    GeneralCategory::SpacingMark,
    // Mn group (included in XID_Continue)
    GeneralCategory::NonspacingMark,
    // Pc group (included in XID_Continue)
    GeneralCategory::ConnectorPunctuation,
    // Additional groups with useful symbols, but usually not valid in identifiers:
    GeneralCategory::OtherNumber,
    GeneralCategory::DashPunctuation,
    GeneralCategory::ClosePunctuation,
    GeneralCategory::FinalPunctuation,
    GeneralCategory::InitialPunctuation,
    GeneralCategory::OtherPunctuation,
    GeneralCategory::OpenPunctuation,
    GeneralCategory::CurrencySymbol,
    GeneralCategory::ModifierSymbol,
    GeneralCategory::MathSymbol,
    GeneralCategory::OtherSymbol,
];

#[allow(clippy::trivially_copy_pass_by_ref)]
fn cms_serialize_score_type<S>(
    val: &Option<TestcaseScoreAggregator>,
    ser: S,
) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    match val {
        Some(TestcaseScoreAggregator::Sum) => ser.serialize_str("Sum"),
        Some(TestcaseScoreAggregator::Min) => ser.serialize_str("GroupMin"),
        None => ser.serialize_none(),
    }
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(untagged)]
pub(super) enum ScoreTypeGroupParameters {
    List((f64, String)),
    Dict {
        max_score: f64,
        testcases: Vec<String>,
        always_show_testcases: bool,
    },
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(untagged)]
pub(super) enum ScoreTypeParameters {
    Sum(f64),
    Group(Vec<ScoreTypeGroupParameters>),
}

/// Deserialized data from the task.yaml of a IOI format task.
#[derive(Debug, Serialize, Deserialize)]
pub(super) struct TaskYAML {
    /// The name of the task (the short one).
    #[serde(alias = "nome_breve")]
    pub name: String,
    /// The title of the task (the long one).
    #[serde(alias = "nome")]
    pub title: String,
    /// The score type to use for this task.
    #[serde(serialize_with = "cms_serialize_score_type")]
    pub score_type: Option<TestcaseScoreAggregator>,
    /// The parameters of the score type.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub score_type_parameters: Option<ScoreTypeParameters>,
    /// The number of inputs of the task
    #[serde(skip_serializing_if = "Option::is_none")]
    pub n_input: Option<usize>,
    /// The number of decimal digits when displaying the scores.
    #[serde(default)]
    pub score_precision: usize,
    /// The primary language used when importing the task.
    pub primary_language: Option<String>,

    /// The time limit for the execution of the solutions, if not set it's unlimited.
    #[serde(alias = "timeout")]
    pub time_limit: Option<f64>,
    /// The memory limit in MiB of the execution of the solution, if not set it's unlimited.
    #[serde(alias = "memlimit")]
    pub memory_limit: Option<u64>,

    /// Whether this is an output only task. Defaults to false.
    #[serde(default)]
    pub output_only: bool,
    /// The input file for the solutions, usually 'input.txt' or '' (stdin). Defaults to `''`.
    #[serde(default = "default_infile")]
    pub infile: String,
    /// The output file for the solutions, usually 'output.txt' or '' (stdout). Defaults to `''`.
    #[serde(default = "default_outfile")]
    pub outfile: String,

    /// An integer that defines the difficulty of the task. Used only in booklet compilations.
    pub difficulty: Option<u8>,
    /// An integer that defines the level inside a _syllabus_ (for example for the Olympiads in
    /// Teams). Used only in booklet compilations.
    pub syllabuslevel: Option<u8>,

    /// Number of solution processes to spawn in parallel in a communication task.
    pub num_processes: Option<u8>,
    /// The type of communication for the solution in a communication task.
    ///
    /// Can be either "std_io" for using stdin/stdout, or "fifo_io" for using pipes given in argv.
    /// Defaults to "fifo_io".
    #[serde(default = "UserIo::fifo_io")]
    pub user_io: UserIo,

    /// Time limit for the controller execution.
    pub controller_time_limit: Option<f64>,
    /// Wall time limit for the controller execution.
    pub controller_wall_time_limit: Option<f64>,
    /// Memory limit in MiB for the controller execution.
    pub controller_memory_limit: Option<u64>,
    /// Upper bound on the number of processes the controller can spawn.
    pub controller_process_limit: Option<usize>,
    /// Whether the solution processes are assumed to be concurrent (wall time max-ed, memory summed)
    /// or sequential (wall time sum-ed, memory max-ed).
    pub interactive_concurrent: Option<bool>,

    /// Compatibility with cms, unused.
    pub score_mode: Option<String>,
    /// Compatibility with cms, unused.
    pub token_mode: Option<String>,
    /// Compatibility with cms, unused.
    pub public_testcases: Option<String>,
    /// Compatibility with cms, not directly used.
    pub feedback_level: Option<String>,
}

/// Deserialized data from the task.yaml of a IOI format task.
#[derive(Debug, Serialize, Deserialize)]
pub(super) struct TaskYAMLOrig {
    /// The name of the task (the short one).
    #[serde(default)]
    pub name: String,
    /// The title of the task (the long one).
    pub title: String,
    /// The score type to use for this task.
    pub score_type: Option<TestcaseScoreAggregator>,
    /// The number of decimal digits when displaying the scores.
    #[serde(default)]
    pub score_precision: usize,
    /// The primary language used when importing the task.
    pub primary_language: Option<String>,

    /// The time limit for the execution of the solutions.
    pub time_limit: f64,
    /// The memory limit in MiB of the execution of the solution.
    pub memory_limit: u64,

    /// Whether this is an output only task. Defaults to false.
    #[serde(default)]
    pub output_only: bool,
    /// The input file for the solutions, usually 'input.txt' or '' (stdin). Defaults to `''`.
    #[serde(default)]
    pub infile: String,
    /// The output file for the solutions, usually 'output.txt' or '' (stdout). Defaults to `''`.
    #[serde(default)]
    pub outfile: String,

    /// An integer that defines the difficulty of the task. Used only in booklet compilations.
    pub difficulty: Option<u8>,
    /// An integer that defines the level inside a _syllabus_ (for example for the Olympiads in
    /// Teams). Used only in booklet compilations.
    pub syllabuslevel: Option<u8>,

    /// Number of solution processes to spawn in parallel in a communication task.
    pub num_processes: Option<u8>,
    /// The type of communication for the solution in a communication task.
    ///
    /// Can be either "std_io" for using stdin/stdout, or "fifo_io" for using pipes given in argv.
    /// Defaults to "fifo_io".
    #[serde(default = "UserIo::std_io")]
    pub user_io: UserIo,

    /// Time limit for the controller execution.
    pub controller_time_limit: Option<f64>,
    /// Wall time limit for the controller execution.
    pub controller_wall_time_limit: Option<f64>,
    /// Memory limit in MiB for the controller execution.
    pub controller_memory_limit: Option<u64>,
    /// Upper bound on the number of processes the controller can spawn.
    pub controller_process_limit: Option<usize>,
    /// Whether the solution processes are assumed to be concurrent (wall time max-ed, memory summed)
    /// or sequential (wall time sum-ed, memory max-ed).
    pub interactive_concurrent: Option<bool>,

    /// Compatibility with cms, not directly used.
    pub feedback_level: Option<String>,
}

impl TaskYAMLOrig {
    pub(super) fn into_task_yaml(self, task_dir: &Path) -> TaskYAML {
        TaskYAML {
            name: task_dir.file_name().unwrap().to_string_lossy().to_string(),
            title: self.title,
            score_type: self.score_type,
            score_type_parameters: None,
            n_input: None,
            score_precision: self.score_precision,
            primary_language: Some(self.primary_language.unwrap_or_else(|| "en".into())),
            time_limit: Some(self.time_limit),
            memory_limit: Some(self.memory_limit),
            output_only: self.output_only,
            infile: self.infile,
            outfile: self.outfile,
            difficulty: self.difficulty,
            syllabuslevel: self.syllabuslevel,
            num_processes: self.num_processes,
            user_io: self.user_io,
            controller_time_limit: Some(
                self.controller_time_limit.unwrap_or(self.time_limit + 1.0),
            ),
            controller_wall_time_limit: Some(
                self.controller_wall_time_limit
                    .unwrap_or(self.controller_time_limit.unwrap_or(self.time_limit) * 3.0 + 1.0),
            ),
            controller_memory_limit: Some(
                self.controller_memory_limit.unwrap_or(self.memory_limit),
            ),
            controller_process_limit: Some(self.controller_process_limit.unwrap_or(200)),
            interactive_concurrent: Some(self.interactive_concurrent.unwrap_or(true)),
            score_mode: Some("max_subtask".into()),
            token_mode: Some("disabled".into()),
            public_testcases: Some("all".into()),
            feedback_level: Some(self.feedback_level.clone().unwrap_or("full".to_string())),
        }
    }
}

/// The iterator item type when following the task input testcases.
#[derive(Debug, Clone)]
pub(crate) enum TaskInputEntry {
    /// Create a new subtask given its information.
    Subtask(SubtaskInfo),
    /// Create a new testcase inside the last subtask given its information. `Testcase` can be sent
    /// only after at least one `Subtask`.
    Testcase(TestcaseInfo),
}

/// Given the path to the task directory, try to parse the task inside of it assuming the format is
/// `italian_yaml`.
///
/// `italian_yaml` format is structured as follow:
/// * `task.yaml.orig` or `task.yaml` - file with the task information
/// * `gen/` - folder with the generator and validator
///     * `generator.xxx` (also `generatore`)
///     * `validator.xxx` (also `valida`)
///     * `GEN` - subtask and testcase specifications
/// * `sol/` - folder with solutions, graders and stubs
///     * `solution.xxx` the official solution (also `soluzione`)
///     * other solutions with different names
/// * `check/` - folder with the checker (also `cor/`)
///     * `checker.xxx` (also `correttore`)
/// * `input/` - folder with the input files
/// * `output/` - folder with the output files
/// * `statement/` - folder with the statement (also `testo`)
///
/// A task must have a generator (and a GEN file) or the input files should be  put in `input/`.
/// The official solution must be present or the output files should be put in `output/`.
pub fn parse_task<P: AsRef<Path>>(
    task_dir: P,
    eval_config: &EvaluationConfig,
) -> Result<IOITask, Error> {
    let task_dir = task_dir.as_ref();

    let task_yaml_path = task_dir.join("task.yaml");
    let task_yaml_orig_path = task_dir.join("task.yaml.orig");
    let task_yaml_overwrite: bool;
    let mut yaml: TaskYAML;
    if task_yaml_orig_path.exists() {
        task_yaml_overwrite = true;
        let file = File::open(&task_yaml_orig_path).with_context(|| {
            format!(
                "Cannot open task.yaml.orig from {}",
                task_yaml_orig_path.display()
            )
        })?;
        let yaml_orig: TaskYAMLOrig =
            serde_yaml::from_reader(file).context("Failed to deserialize task.yaml.orig")?;
        yaml = yaml_orig.into_task_yaml(task_dir);
    } else if task_yaml_path.exists() {
        task_yaml_overwrite = false;
        let file = File::open(&task_yaml_path)
            .with_context(|| format!("Cannot open task.yaml from {}", task_yaml_path.display()))?;
        yaml = serde_yaml::from_reader(file).context("Failed to deserialize task.yaml")?;
    } else {
        bail!("No task.yaml found in {}", task_dir.display());
    }
    debug!("The yaml is {yaml:#?}");

    let map_file = |file: String| -> Option<PathBuf> {
        match file.as_ref() {
            "" => None,
            _ => Some(file.into()),
        }
    };
    let infile = map_file(yaml.infile.clone());
    let outfile = map_file(yaml.outfile.clone());

    let graders = list_files(task_dir, vec!["sol/grader.*", "sol/stub.*"]);
    let grader_map = Arc::new(GraderMap::new(graders));
    debug!("The graders are: {grader_map:#?}");

    let interactive = parse_interactive_task_data(task_dir, &yaml)?;
    let communication = parse_communication_task_data(task_dir, &yaml)?;

    if interactive.is_some() && communication.is_some() {
        bail!("A task cannot be both interactive (has a controller) and communication (has a manager).");
    }

    let task_type = if let Some(inter) = interactive {
        inter
    } else if let Some(comm) = communication {
        comm
    } else {
        parse_batch_task_data(task_dir, grader_map.clone())?
    };

    let gen_gen = task_dir.join("gen").join("GEN");
    let cases_gen = task_dir.join("gen").join("cases.gen");
    let output_generator: Box<dyn Fn(TestcaseId) -> OutputGenerator> =
        if let TaskType::Batch(_) = &task_type {
            Box::new(
                detect_output_generator(task_dir.to_path_buf(), grader_map.clone())
                    .context("Failed to detect output generator")?,
            )
        } else {
            Box::new(|_| OutputGenerator::NotAvailable)
        };

    let inputs = if cases_gen.exists() {
        debug!("Parsing testcases from gen/cases.gen");
        let gen = cases_gen::CasesGen::new(&cases_gen, output_generator)?;
        if !eval_config.dry_run {
            gen.write_gen_gen().context("Failed to write gen/GEN")?;
        }
        gen.get_task_entries()
    } else if gen_gen.exists() {
        debug!("Parsing testcases from gen/GEN");
        gen_gen::parse_gen_gen(
            &gen_gen,
            detect_validator(task_dir.into()).context("Failed to detect validator")?,
            output_generator,
        )?
    } else {
        debug!("Using testcases inside input/");
        static_inputs::static_inputs(
            task_dir,
            detect_validator(task_dir.into()).context("Failed to detect validator")?,
            output_generator,
        )
        .collect()
    };

    let mut subtasks = HashMap::new();
    let mut testcases = HashMap::new();
    let mut last_subtask: Option<SubtaskInfo> = None;
    for input in inputs {
        match input {
            TaskInputEntry::Subtask(subtask) => {
                if let Some(last_subtask) = last_subtask.take() {
                    subtasks.insert(last_subtask.id, last_subtask);
                }
                last_subtask = Some(subtask);
            }
            TaskInputEntry::Testcase(testcase) => {
                let st = last_subtask.as_mut().context("Testcase before Subtask")?;
                st.testcases.push(testcase.id);
                st.testcases_owned.push(testcase.id);
                testcases.insert(testcase.id, testcase);
            }
        }
    }
    // insert the last subtask to the map
    if let Some(subtask) = last_subtask.take() {
        subtasks.insert(subtask.id, subtask);
    }

    loop {
        let mut updated = false;
        for st1_id in subtasks.keys().copied().collect_vec() {
            let deps = subtasks.get(&st1_id).unwrap().dependencies.clone();
            for st2_id in deps {
                let ext = subtasks.get(&st2_id).unwrap().testcases.clone();
                let into = subtasks.get_mut(&st1_id).unwrap();
                let before = into.testcases.len();
                into.testcases.extend(ext);
                into.testcases.sort();
                into.testcases.dedup();
                let after = into.testcases.len();
                if before != after {
                    updated = true;
                }
            }
        }
        if !updated {
            break;
        }
    }

    let testcase_score_aggregator = yaml.score_type.unwrap_or(if subtasks.len() == 1 {
        TestcaseScoreAggregator::Sum
    } else {
        TestcaseScoreAggregator::Min
    });
    yaml.score_type = Some(testcase_score_aggregator);

    if task_yaml_overwrite {
        if !task_yaml_path.exists() || is_tm_deletable(&task_yaml_path)? {
            if !eval_config.dry_run {
                let n_input = subtasks
                    .values()
                    .flat_map(|st| st.testcases.clone())
                    .unique()
                    .count();
                yaml.n_input = Some(n_input);

                yaml.score_type_parameters = Some(match testcase_score_aggregator {
                    TestcaseScoreAggregator::Sum => {
                        if subtasks.len() != 1 {
                            bail!(
                                "Cannot write task.yaml with score_type Sum and {} subtasks (CMS Sum expects a single per-testcase score)",
                                subtasks.len()
                            );
                        }
                        let st = subtasks.values().next().unwrap();
                        let per_tc = if n_input == 0 {
                            0.0
                        } else {
                            st.max_score / n_input as f64
                        };
                        ScoreTypeParameters::Sum(per_tc)
                    }
                    TestcaseScoreAggregator::Min => ScoreTypeParameters::Group(
                        subtasks
                            .iter()
                            .sorted_by_key(|(id, _)| *id)
                            .map(|(_, st)| {
                                let testcases = if st.testcases.is_empty() {
                                    // Empty regex "" matches every testcase in Python/CMS.
                                    "^$".to_string()
                                } else {
                                    st.testcases
                                        .iter()
                                        .map(|tc_num| format!("{tc_num:03}"))
                                        .join("|")
                                };
                                ScoreTypeGroupParameters::List((st.max_score, testcases))
                            })
                            .collect(),
                    ),
                });

                let file = File::create(&task_yaml_path).with_context(|| {
                    format!("Cannot open task.yaml from {}", task_yaml_path.display())
                })?;
                let mut buf_file = BufWriter::new(file);
                writeln!(buf_file, "# Generated by task-maker. Do not edit!")?;
                writeln!(buf_file, "# {TM_ALLOW_DELETE_COOKIE}")?;
                writeln!(buf_file, "# Removing or changing the line above will prevent task-maker from touching this file again.")?;
                serde_yaml::to_writer(buf_file, &yaml).context("Failed to serialize task.yaml")?;
            }
        } else {
            warn!("The task.yaml file does not contain {TM_ALLOW_DELETE_COOKIE}. Won't overwrite",);
        }
    } else if subtasks.values().any(|st| !st.dependencies.is_empty()) {
        bail!("Use task.yaml.orig to use subtask dependencies");
    }

    let mut task = IOITask {
        path: task_dir.into(),
        task_type,
        name: yaml.name,
        title: yaml.title,
        time_limit: yaml.time_limit,
        memory_limit: yaml.memory_limit,
        infile,
        outfile,
        testcase_score_aggregator,
        score_precision: yaml.score_precision,
        primary_language: yaml.primary_language,
        subtasks,
        testcases,
        grader_map,
        booklets: Vec::new(),
        difficulty: yaml.difficulty,
        syllabus_level: yaml.syllabuslevel,
        sanity_checks: Arc::new(get_sanity_checks(
            &eval_config
                .disabled_sanity_checks
                .iter()
                .map(String::as_str)
                .collect::<Vec<_>>(),
        )),
        input_validator_generator: InputValidatorGenerator::new(
            detect_validator(task_dir.to_path_buf()).context("Failed to detect validator")?,
        ),
    };
    // split the creation of the task because make_booklets need an instance of Task
    if !eval_config.no_statement {
        task.booklets =
            make_task_booklets(&task, eval_config).context("Failed to make booklets")?;
    }
    Ok(task)
}

/// Check if the file is deletable, i.e. it contains the TM_ALLOW_DELETE_COOKIE
/// Assumes the file exists.
pub(crate) fn is_tm_deletable(path: &Path) -> Result<bool, Error> {
    let buffer = fs::read(path).with_context(|| format!("Cannot read file {}", path.display()))?;
    let content = String::from_utf8_lossy(&buffer);
    Ok(content.contains(TM_ALLOW_DELETE_COOKIE))
}

/// Search for a valid input validator inside the task directory. Will return a function that, given
/// a subtask id, returns an `InputValidator` using that validator. If no validator is found,
/// `InputValidator::AssumeValid` is used.
fn detect_validator(
    task_dir: PathBuf,
) -> Result<impl Fn(Option<SubtaskId>) -> InputValidator, Error> {
    let mut validators = find_source_file(
        &task_dir,
        vec![
            "gen/validator.*",
            "gen/valida.*",
            "gen/validator",
            "gen/valida",
        ],
        &task_dir,
        "Input file validator at",
        None,
        WriteBinTo::path("bin/validator"),
    );
    if validators.len() > 1 {
        let paths = validators.iter().map(|s| s.name()).collect::<Vec<_>>();
        bail!("Multiple validators found: {:?}", paths);
    }
    let validator = validators.pop().map(Arc::new);
    debug!("Detected input validator: {validator:?}");
    Ok(move |st: Option<SubtaskId>| -> InputValidator {
        if let Some(validator) = validator.as_ref() {
            InputValidator::Custom(
                validator.clone(),
                // for legacy support reasons the subtask is passed 1-based
                vec![
                    TM_VALIDATION_FILE_NAME.to_string(),
                    st.map(|x| x + 1).unwrap_or(0).to_string(),
                ],
            )
        } else {
            InputValidator::AssumeValid
        }
    })
}

/// Search for a valid output generator (aka official solution) inside the task directory. Will
/// return a function that, given a testcase id, returns an `OutputGenerator` using that generator.
/// If no generator is found, `OutputGenerator::StaticFile` is used instead.
fn detect_output_generator(
    task_dir: PathBuf,
    grader_map: Arc<GraderMap>,
) -> Result<impl Fn(TestcaseId) -> OutputGenerator, Error> {
    let mut official_solutions = find_source_file(
        &task_dir,
        vec![
            "sol/solution.*",
            "sol/soluzione.*",
            "sol/solution",
            "sol/soluzione",
        ],
        &task_dir,
        "Official solution at",
        Some(grader_map),
        WriteBinTo::path("bin/official_solution"),
    );
    if official_solutions.len() > 1 {
        let paths = official_solutions
            .iter()
            .map(|s| s.name())
            .collect::<Vec<_>>();
        bail!("Multiple official solutions found: {:?}", paths);
    }
    let official_solution = official_solutions.pop().map(Arc::new);
    debug!("Detected output generator: {official_solution:?}");
    let output_directory = task_dir.join("output");
    Ok(move |tc: TestcaseId| -> OutputGenerator {
        if let Some(solution) = official_solution.as_ref() {
            OutputGenerator::Custom(solution.clone(), vec![])
        } else {
            OutputGenerator::StaticFile(output_directory.join(format!("output{tc}.txt")))
        }
    })
}

/// Parse the task components relative to the batch task type.
fn parse_batch_task_data(task_dir: &Path, grader_map: Arc<GraderMap>) -> Result<TaskType, Error> {
    let mut checkers = find_source_file(
        task_dir,
        vec!["check/checker.*", "cor/correttore.*"],
        task_dir,
        "Checker at",
        None,
        WriteBinTo::WithoutExtension,
    );
    if checkers.len() > 1 {
        let paths = checkers.iter().map(|s| s.name()).collect::<Vec<_>>();
        bail!("Multiple checkers found: {:?}", paths)
    }
    let checker = checkers
        .pop()
        .map(|mut c| {
            // Always copy the custom checker.
            c.copy_exe();

            // Link the checker statically. This makes sure that it will work also outside this machine.
            c.link_static();

            Checker::Custom(Arc::new(c))
        })
        .unwrap_or(Checker::WhiteDiff);

    let official_solution = detect_output_generator(task_dir.to_path_buf(), grader_map)
        .context("Failed to detect output generator")?;
    let official_solution = match official_solution(0) {
        gen @ OutputGenerator::Custom(_, _) => Some(gen),
        _ => None,
    };
    Ok(TaskType::Batch(BatchTypeData {
        output_generator: official_solution,
        checker,
    }))
}

/// Parse the task components relative to the interactive task type.
fn parse_interactive_task_data(
    task_dir: &Path,
    yaml: &TaskYAML,
) -> Result<Option<TaskType>, Error> {
    let mut controllers = find_source_file(
        task_dir,
        vec!["check/controller.*", "cor/controller.*"],
        task_dir,
        "Interactive controller at",
        None,
        WriteBinTo::WithoutExtension,
    );
    if controllers.len() > 1 {
        let paths = controllers.iter().map(|s| s.name()).collect::<Vec<_>>();
        bail!("Multiple controllers found: {:?}", paths);
    }
    let mut controller = if let Some(controller) = controllers.pop() {
        controller
    } else {
        return Ok(None);
    };

    // Always copy the controller.
    controller.copy_exe();

    // Link the controller statically. This makes sure that it will work also outside this machine.
    controller.link_static();

    Ok(Some(TaskType::Interactive(InteractiveTypeData {
        controller: Arc::new(controller),
        controller_time_limit: yaml.controller_time_limit,
        controller_wall_time_limit: yaml.controller_wall_time_limit,
        controller_memory_limit: yaml.controller_memory_limit,
        controller_process_limit: yaml.controller_process_limit,
        concurrent: yaml.interactive_concurrent,
    })))
}

/// Parse the task components relative to the communication task type.
fn parse_communication_task_data(
    task_dir: &Path,
    yaml: &TaskYAML,
) -> Result<Option<TaskType>, Error> {
    let mut managers = find_source_file(
        task_dir,
        vec!["check/manager.*", "cor/manager.*"],
        task_dir,
        "Communication manager at",
        None,
        WriteBinTo::WithoutExtension,
    );
    if managers.len() > 1 {
        let paths = managers.iter().map(|s| s.name()).collect::<Vec<_>>();
        bail!("Multiple managers found: {:?}", paths);
    }
    let mut manager = if let Some(manager) = managers.pop() {
        manager
    } else {
        return Ok(None);
    };

    // Always copy the manager.
    manager.copy_exe();

    // Link the manager statically. This makes sure that it will work also outside this machine.
    manager.link_static();

    Ok(Some(TaskType::Communication(CommunicationTypeData {
        manager: Arc::new(manager),
        num_processes: yaml.num_processes.unwrap_or(1),
        user_io: yaml.user_io,
    })))
}

/// The default value for the `infile` field of task.yaml.
fn default_infile() -> String {
    "input.txt".into()
}

/// The default value for the `outfile` field of task.yaml.
fn default_outfile() -> String {
    "output.txt".into()
}

/// Normalize and validate the content of the subtask name.
pub(super) fn cleanup_subtask_name(id: &str) -> Result<String, Error> {
    let id = id.trim();

    let fail = |err| Err(anyhow!("'{}' is not a valid identifier: {}", id, err));

    // Normalize the identifier to avoid similar but different characters.
    let normalized = id.nfkc().collect::<String>();

    if normalized.is_empty() {
        return fail("must be non-empty");
    }
    if normalized.starts_with('-') {
        return fail("must not start with a dash (-)");
    }
    for ch in normalized.chars() {
        if ch == '*' {
            return fail("must not contain asterisks (*)");
        }
        if ch == '?' {
            return fail("must not contain question marks (?)");
        }
        let category = GeneralCategory::of(ch);
        if !VALID_SUBTASK_NAME_CHARACTER_CATEGORIES.contains(&category) {
            return fail(&format!(
                "contains an invalid character '{}' ({})",
                ch,
                ch.escape_default()
            ));
        }
    }
    Ok(normalized)
}
